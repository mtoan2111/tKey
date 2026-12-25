// SPDX-License-Identifier: GPL-2.0-or-later
// Whether a program in a terminal is asking for a password.
#pragma once
#include <fcntl.h>
#include <glib.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <termios.h>
#include <unistd.h>

// Whether the program in front in this terminal runs as another user, as sudo does.
static gboolean other_user_in_front(dev_t terminal) {
    GDir *all = g_dir_open("/proc", 0, NULL);
    const char *name;
    gboolean found = FALSE;
    while (all && !found && (name = g_dir_read_name(all))) {
        char path[64], *text = NULL;
        if (!g_ascii_isdigit(*name)) continue;
        g_snprintf(path, sizeof path, "/proc/%s/stat", name);
        if (!g_file_get_contents(path, &text, NULL, NULL)) continue;
        // The name in brackets can hold anything, so read from the last one.
        char *rest = strrchr(text, ')'), state;
        int parent, group, session, tty, front;
        struct stat owner;
        if (rest && sscanf(rest + 1, " %c %d %d %d %d %d", &state, &parent, &group, &session, &tty, &front) == 6
            && (dev_t)tty == terminal && group == front && stat(path, &owner) == 0)
            found = owner.st_uid != geteuid();
        g_free(text);
    }
    if (all) g_dir_close(all);
    return found;
}

// A terminal does not tell an input method, but the program turns the echo off and
// still reads whole lines, which editors and shells do not. sudo can also show a
// star for every letter; then it reads single keys and leaves Enter translated.
//
// Which terminal has the focus is not known, so a question in any of them counts.
static gboolean password_asked(void) {
    GDir *all = g_dir_open("/dev/pts", 0, NULL);
    const char *name;
    gboolean asked = FALSE;
    while (all && !asked && (name = g_dir_read_name(all))) {
        char path[64];
        struct termios mode;
        struct stat info;
        if (!g_ascii_isdigit(*name)) continue;
        g_snprintf(path, sizeof path, "/dev/pts/%s", name);
        int file = open(path, O_RDONLY | O_NOCTTY | O_NONBLOCK | O_CLOEXEC);
        if (file < 0) continue;
        if (tcgetattr(file, &mode) == 0 && !(mode.c_lflag & ECHO))
            asked = mode.c_lflag & ICANON
                || (mode.c_iflag & ICRNL && mode.c_oflag & OPOST && fstat(file, &info) == 0 && other_user_in_front(info.st_rdev));
        close(file);
    }
    if (all) g_dir_close(all);
    return asked;
}
