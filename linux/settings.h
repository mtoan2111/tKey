// SPDX-License-Identifier: GPL-2.0-or-later
// The user's choices and abbreviations, in ~/.config/tkey.
#pragma once
#include <gio/gio.h>
#include <string.h>
#include <unistd.h>
#include "tkey.h"

static struct { gboolean vietnamese, vni, modern, expand; } settings = { TRUE, FALSE, FALSE, FALSE };

static char *config_path(const char *name) {
    return g_build_filename(g_get_user_config_dir(), "tkey", name, NULL);
}

static void load_settings(void) {
    char *path = config_path("settings.ini");
    GKeyFile *file = g_key_file_new();
    if (g_key_file_load_from_file(file, path, G_KEY_FILE_NONE, NULL)) {
        struct { const char *name; gboolean *value; } all[] = {
            { "Vietnamese", &settings.vietnamese }, { "VNI", &settings.vni },
            { "Modern", &settings.modern }, { "Expand", &settings.expand } };
        for (guint i = 0; i < G_N_ELEMENTS(all); ++i) {
            GError *error = NULL;
            gboolean value = g_key_file_get_boolean(file, "tKey", all[i].name, &error);
            if (error) g_error_free(error);
            else *all[i].value = value;
        }
    }
    g_key_file_free(file);
    g_free(path);
}

static void save_settings(void) {
    char *path = config_path("settings.ini"), *folder = g_path_get_dirname(path);
    g_mkdir_with_parents(folder, 0700);
    GKeyFile *file = g_key_file_new();
    g_key_file_set_boolean(file, "tKey", "Vietnamese", settings.vietnamese);
    g_key_file_set_boolean(file, "tKey", "VNI", settings.vni);
    g_key_file_set_boolean(file, "tKey", "Modern", settings.modern);
    g_key_file_set_boolean(file, "tKey", "Expand", settings.expand);
    GError *error = NULL;
    if (!g_key_file_save_to_file(file, path, &error)) {
        g_warning("tKey: %s", error->message);
        g_error_free(error);
    }
    g_key_file_free(file);
    g_free(folder);
    g_free(path);
}

// One abbreviation a line: the code, a Tab and the text, as Windows and macOS
// export them. Without a Tab the first space separates the two.
static void load_abbreviations(void) {
    char *path = config_path("gotat.txt"), *text = NULL;
    gsize length = 0;
    if (g_file_get_contents(path, &text, &length, NULL) && length <= 512 * 1024 && g_utf8_validate(text, length, NULL)) {
        char **lines = g_strsplit(g_str_has_prefix(text, "\xef\xbb\xbf") ? text + 3 : text, "\n", -1);
        for (char **line = lines; *line; ++line) {
            char *gap = strchr(*line, '\t');
            if (!gap) gap = strchr(*line, ' ');
            if (**line == '#' || !gap) continue;
            *gap = 0;
            tk_add(g_strstrip(*line), g_strstrip(gap + 1));
        }
        g_strfreev(lines);
    }
    g_free(text);
    g_free(path);
}

static void apply_settings(void) {
    tk_configure(false, settings.modern, false);
    tk_options(true, settings.expand);
    tk_features(settings.vni ? 1 : 0, 0, settings.vietnamese ? 0 : 4, "");
    if (settings.expand) load_abbreviations();
}

// Opens the list in the user's text editor, with an explanation the first time.
static void open_abbreviations(void) {
    char *path = config_path("gotat.txt"), *folder = g_path_get_dirname(path);
    g_mkdir_with_parents(folder, 0700);
    if (!g_file_test(path, G_FILE_TEST_EXISTS))
        g_file_set_contents(path,
            "# Gõ tắt của tKey. Mỗi dòng gồm mã, một phím Tab và nội dung.\n"
            "# Lưu tệp là dùng được ngay: gõ mã rồi nhấn phím cách.\n"
            "# Dòng bắt đầu bằng dấu # bị bỏ qua. Xoá dấu # ở dòng dưới để thử.\n"
            "#tp\tthành phố\n", -1, NULL);
    // GNOME Shell 42 starts IBus without it, and then no editor finds the display.
    if (!g_getenv("XDG_RUNTIME_DIR")) {
        char *run = g_strdup_printf("/run/user/%u", (unsigned)getuid());
        if (g_file_test(run, G_FILE_TEST_IS_DIR)) g_setenv("XDG_RUNTIME_DIR", run, TRUE);
        g_free(run);
    }
    char *uri = g_filename_to_uri(path, NULL, NULL);
    GError *error = NULL;
    if (!g_app_info_launch_default_for_uri(uri, NULL, &error)) {
        g_warning("tKey: %s", error->message);
        g_error_free(error);
    }
    g_free(uri);
    g_free(folder);
    g_free(path);
}
