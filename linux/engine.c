// SPDX-License-Identifier: GPL-2.0-or-later
// Vietnamese input for IBus without a preedit: every letter goes straight into
// the application, and a letter that changes is erased and written again.
//
// How the old letters are erased depends on the application:
//   surrounding  it lets an input method delete text next to the caret. Letters
//                are committed too, so that everything arrives by one route. Only
//                once it has shown that it reports the text that was typed.
//   terminal     it passes committed text on to a program, for which DEL erases:
//                both go in one commit. Terminals may claim surrounding text and
//                then ignore the deletion, so this is decided first.
//   backspace    neither, or GNOME Shell stands in between: up to GNOME 47 the
//                whole session ends when an input method deletes more letters
//                than the application has reported. Backspace is sent as a key,
//                which committed text can overtake. So the text waits until the
//                application reports the letters gone, or a moment if it does
//                not report, and keys typed meanwhile wait too. Before that, the
//                application must report that the old letters are there at all:
//                a page can empty its field without telling an input method.
//   compose      GNOME Shell 50 loses keys sent by an input method, so a field that
//                only catches keys, as in Google Docs, cannot be told to erase. There
//                and only there the word is shown as a preedit until it ends.
#include <ibus.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "tkey.h"
#include "settings.h"
#include "terminal.h"

typedef enum { AUTO, SURROUNDING, TERMINAL, BACKSPACE, COMPOSE } Erase;

typedef struct {
    IBusEngine parent;
    guint purpose;
    guint caps;
    gboolean reports; // It reports the text after a Backspace.
    int missed;       // Reports that should have come and did not.
    gboolean silent;  // It did not answer the last question.
    gboolean agrees;  // It has reported text that tKey wrote, so it is believed.
    gboolean tells_gone; // It has reported letters gone after a Backspace.
    gboolean holds;   // It has shown a word of several letters, so it keeps text.
    gboolean prompt;  // Without GNOME Shell: it reports right after an edit, not before the next key.
    gboolean captures; // Its field is only a catcher for keys and empties itself.
    gboolean shell;   // GNOME Shell passes everything on to the application.
    gboolean wayland; // IBus itself does, as in KDE. That is like GNOME Shell from 50 on.
} TKeyEngine;
typedef struct { IBusEngineClass parent; } TKeyEngineClass;
G_DEFINE_TYPE(TKeyEngine, tkey_engine, IBUS_TYPE_ENGINE)

// IBUS_INPUT_PURPOSE_TERMINAL, which older headers do not have.
#define PURPOSE_TERMINAL 10

static Erase chosen = AUTO;

// Of GNOME Shell. From 50 on it loses every key an input method sends, but deletes
// text safely: what is not there is refused and no longer ends the session.
static int shell_version;
#define KEYS_LOST 50
// Before this it gave the caret in bytes.
#define CARET_IN_LETTERS 46
// Before this it did not pass on that a field is empty, and the applications of that
// time do not answer when asked for their text. What tKey wrote is trusted then.
#define EMPTY_TOLD 44

static void find_shell_version(void) {
    GDBusConnection *session = g_bus_get_sync(G_BUS_TYPE_SESSION, NULL, NULL);
    GVariant *reply = session ? g_dbus_connection_call_sync(session, "org.gnome.Shell", "/org/gnome/Shell",
        "org.freedesktop.DBus.Properties", "Get", g_variant_new("(ss)", "org.gnome.Shell", "ShellVersion"),
        G_VARIANT_TYPE("(v)"), G_DBUS_CALL_FLAGS_NO_AUTO_START, 1000, NULL, NULL) : NULL;
    if (reply) {
        GVariant *value;
        g_variant_get(reply, "(v)", &value);
        if (g_variant_is_of_type(value, G_VARIANT_TYPE_STRING)) shell_version = atoi(g_variant_get_string(value, NULL));
        g_variant_unref(value);
        g_variant_unref(reply);
    }
    if (session) g_object_unref(session);
}

static gboolean keys_lost(const TKeyEngine *self) {
    return self->wayland || (self->shell && shell_version >= KEYS_LOST);
}

static gboolean empty_untold(const TKeyEngine *self) {
    return self->shell && !self->wayland && shell_version < EMPTY_TOLD;
}

// What tKey has written of the current word, to recognise it in the text the
// application reports. Cleared with the word.
static uint16_t word[64];
static int written;
static gint64 last_edit;
// How long before that the change before it was.
static int pause_before;
// How much of the start of the word no recent edit has touched: reports that are
// still on their way have that much of it too.
static int untouched;
// The letter just typed.
static uint16_t typed;
// The word changed since the application last reported it whole.
static gboolean stale;
// The last change was a key passed on, not text written by tKey.
static gboolean by_key;
// The application has reported the word since the last key.
static gboolean seen_since_key;

// Firefox resets the input method within 2 ms of every edit tKey makes. A reset
// that close to an edit is an answer to it and not the user moving away.
#define ECHO_MS 40
// Text reported sooner than this after an edit may be from before it, or from
// halfway: old letters gone, new ones not there yet.
#define SETTLED_MS 150
// A busy computer can take this long to show a change.
#define LATE_MS 500

static int since_edit(void) {
    gint64 ms = (g_get_monotonic_time() - last_edit) / 1000;
    return ms > G_MAXINT ? G_MAXINT : (int)ms;
}

// What a report right after a change makes likely. The editor of VS Code gives a wrong
// caret for a moment, so only the last report before the next key counts.
static enum { NONE, MOVED, EMPTIED } doubt;

static void forget_word(void) {
    tk_reset();
    doubt = NONE;
    written = untouched = typed = 0;
}

static void remember(int erase, const uint16_t *units, int count) {
    pause_before = since_edit();
    if (pause_before >= SETTLED_MS) untouched = written;
    last_edit = g_get_monotonic_time();
    written = erase < written ? written - erase : 0;
    untouched = MIN(untouched, written);
    stale = TRUE;
    for (int i = 0; i < count; ++i) {
        gboolean ends = units[i] < 128 && !g_ascii_isalnum((gchar)units[i]);
        if (ends || written == G_N_ELEMENTS(word)) written = untouched = 0;
        if (!ends) word[written++] = units[i];
    }
}

static Erase route(const TKeyEngine *self) {
    if (chosen != AUTO) return chosen;
    if (self->purpose == PURPOSE_TERMINAL) return TERMINAL;
    if (keys_lost(self)) return self->captures ? COMPOSE : SURROUNDING;
    if (self->shell || self->captures) return BACKSPACE;
    // Google Docs in Firefox offers the text of a hidden field that is always empty,
    // so deleting there must wait until the application has shown what was typed.
    return self->caps & IBUS_CAP_SURROUNDING_TEXT && self->agrees ? SURROUNDING : BACKSPACE;
}

static gboolean protected_field(const TKeyEngine *self) {
    return self->purpose == IBUS_INPUT_PURPOSE_PASSWORD || self->purpose == IBUS_INPUT_PURPOSE_PIN;
}

static void stroke(IBusEngine *engine, guint keyval, guint keycode) {
    ibus_engine_forward_key_event(engine, keyval, keycode, 0);
    ibus_engine_forward_key_event(engine, keyval, keycode, IBUS_RELEASE_MASK);
}

// GNOME Shell passes on only the last of several texts committed at nearly the same
// time, so they are joined while keys that had to wait are worked off, and nothing
// is asked of the application right after a text.
static GString *joined;
static gint64 last_commit;

static void commit(IBusEngine *engine, const uint16_t *units, int count) {
    char *text = g_utf16_to_utf8(units, count, NULL, NULL, NULL);
    if (!text) return;
    if (joined) {
        g_string_append(joined, text);
        g_free(text);
        return;
    }
    last_commit = g_get_monotonic_time();
    ibus_engine_commit_text(engine, ibus_text_new_from_string(text));
    g_free(text);
}

// The compose route: what the preedit shows.
static uint16_t composed[2 * TK_CAPACITY];
static int composing;

static void show_composed(TKeyEngine *self) {
    char *text = g_utf16_to_utf8(composed, composing, NULL, NULL, NULL);
    // Whoever takes the focus away gets the word written.
    ibus_engine_update_preedit_text_with_mode(&self->parent, ibus_text_new_from_string(text ? text : ""),
        (guint)composing, composing > 0, IBUS_ENGINE_PREEDIT_COMMIT);
    g_free(text);
}

static void end_composing(TKeyEngine *self) {
    if (!composing) return;
    int count = composing;
    composing = 0;
    // The text takes the preedit's place in one step. Hidden first, the terminal of
    // VS Code now and then writes the word twice.
    commit(&self->parent, composed, count);
    show_composed(self);
}

// For a key that goes on to the application. The terminal of VS Code writes the word
// twice when Enter comes right behind it, and a key cannot be sent later.
#define APART_MS 30
static void end_before_key(TKeyEngine *self) {
    if (!composing) return;
    end_composing(self);
    if (!joined) g_usleep(APART_MS * 1000);
}

// False when letters would have to change that were written before the preedit.
static gboolean compose(TKeyEngine *self, int erase, const uint16_t *units, int count) {
    if (erase > composing) return FALSE;
    composing -= erase;
    if (composing + count > (int)G_N_ELEMENTS(composed)) end_composing(self);
    memcpy(composed + composing, units, (size_t)count * sizeof *units);
    composing += count;
    if (count && units[count - 1] < 128 && !g_ascii_isalnum((gchar)units[count - 1])) end_composing(self);
    else show_composed(self);
    return TRUE;
}

// The backspace route. Committed text overtakes Backspace keys, so it has to wait
// until they have arrived, and keys typed meanwhile are held.
//
// Through GNOME Shell, an application that reports its text after a Backspace is
// waited for. Others get a pause, as do old X applications, one step at a time:
// the bridge to those loses one of two Backspaces in a row.
#define PACE_MS 20
#define LET_GO_MS 4
#define ASK_MS 5
// How long to wait for a report. An application that has reported before does so
// again, but on a busy computer it can take a second.
#define FIRST_MS 300
#define REPORT_MS 1500
#define PROBE_MS 120
// Now and then Firefox says nothing after an edit until the next real key.
#define TRUST_MS 60
// Without GNOME Shell in between a report comes by itself, if at all.
#define DIRECT_MS 100
#define AHEAD_MS 8
typedef struct { guint keyval, keycode, state; } Key;
static GQueue held = G_QUEUE_INIT;
static uint16_t waiting[4 * TK_CAPACITY];
static int waiting_count, waiting_erase;
static guint timer;
// The application has seen a key go down since tKey last let one go.
static gboolean key_down;

// What is waited for: the report of the whole old word, and then of its letters
// being gone. In PAUSE nothing is known of the text and time alone decides. PROBE
// finds out once whether the field shows what is typed at all.
static enum { NOTHING, WHOLE, GONE, PAUSE, PROBE } awaiting;
static gint64 waiting_since, edit_before;
static Key cause;
static uint16_t before[G_N_ELEMENTS(word)];
static int before_count, before_untouched, kept, erased;
static gboolean before_seen, answered, key_before;
// The letters are gone, but the text looks different from what was expected.
static gboolean odd;
// The last report: the caret, whether text is selected, and how much follows.
static int caret_at, after_caret;
static gboolean selected;
// The text of the last report and where its caret is, for GNOME Shell counts in it.
static char *reported;
static guint reported_caret;
static gint64 last_report;

static gboolean handle_key(TKeyEngine *self, const Key *key);

static int ms_since(gint64 then) {
    return (int)MIN((g_get_monotonic_time() - then) / 1000, G_MAXINT);
}

// Firefox and LibreOffice keep the report of text they were given until something
// else happens. An empty commit writes nothing and makes them report.
static void ask(TKeyEngine *self) {
    if (!self->shell || ms_since(last_commit) < PACE_MS) return;
    if (!selected) ibus_engine_commit_text(&self->parent, ibus_text_new_from_static_string(""));
}

static void stop_timer(void) {
    if (timer) g_source_remove(timer);
    timer = 0;
}

static gboolean pace(gpointer data);

static gboolean typed_letter(const Key *key) {
    return key->keyval < 128 && g_ascii_isalnum((gchar)key->keyval);
}

// A letter or Backspace without Ctrl, Alt or Super.
static gboolean plain(const Key *key) {
    return !(key->state & (IBUS_RELEASE_MASK | IBUS_CONTROL_MASK | IBUS_MOD1_MASK | IBUS_MOD4_MASK | IBUS_SUPER_MASK))
        && (key->keyval == IBUS_KEY_BackSpace || (key->keyval >= 32 && key->keyval < 127));
}

static void take_in_held(void);
static void delete_and_write(TKeyEngine *self);
static void await(TKeyEngine *self, int what);

// Works off the held keys, of which there are only letters and Backspace, in one go.
static void write_held(TKeyEngine *self) {
    if (!self->captures) {
        waiting_count = waiting_erase = 0;
        memcpy(before, word, sizeof before);
        before_count = written;
        take_in_held();
        delete_and_write(self);
        return;
    }
    joined = g_string_new(NULL);
    while (!g_queue_is_empty(&held)) {
        Key *key = g_queue_pop_head(&held);
        uint16_t letter = (uint16_t)key->keyval;
        if (!handle_key(self, key) && key->keyval != IBUS_KEY_BackSpace) commit(&self->parent, &letter, 1);
        g_free(key);
    }
    GString *all = joined;
    joined = NULL;
    if (all->len) {
        last_commit = g_get_monotonic_time();
        ibus_engine_commit_text(&self->parent, ibus_text_new_from_string(all->str));
    }
    g_string_free(all, TRUE);
    // The text took the preedit away.
    if (composing) show_composed(self);
}

static void release_keys(TKeyEngine *self) {
    if (keys_lost(self) && !timer && !g_queue_is_empty(&held)) {
        write_held(self);
        return;
    }
    if (self->prompt && route(self) == SURROUNDING && !timer && !g_queue_is_empty(&held) && plain(g_queue_peek_head(&held))) {
        waiting_count = waiting_erase = 0;
        memcpy(before, word, sizeof before);
        before_count = written;
        take_in_held();
        if (waiting_erase && before_count) await(self, WHOLE);
        else delete_and_write(self);
        return;
    }
    while (!timer && !g_queue_is_empty(&held)) {
        if (!self->shell && plain(g_queue_peek_head(&held))) {
            pace(self);
            return;
        }
        Key *key = g_queue_pop_head(&held);
        if (!handle_key(self, key)) {
            ibus_engine_forward_key_event(&self->parent, key->keyval, key->keycode, key->state);
            if (!self->shell) {
                ibus_engine_forward_key_event(&self->parent, key->keyval, key->keycode, key->state | IBUS_RELEASE_MASK);
                timer = g_timeout_add(PACE_MS, pace, self);
            }
        }
        g_free(key);
    }
}

static void write_waiting(TKeyEngine *self) {
    last_edit = g_get_monotonic_time();
    if (waiting_count) commit(&self->parent, waiting, waiting_count);
    waiting_count = 0;
}

// Works the letters typed meanwhile into the text that is still to be written.
// One by one they would go wrong: the bridge to old X applications hands keys sent
// in a row back to tKey, the last one first, and the terminal of VS Code loses text
// that comes in several pieces.
static void take_in_held(void) {
    while (!g_queue_is_empty(&held) && plain(g_queue_peek_head(&held))
        && waiting_count <= (int)G_N_ELEMENTS(waiting) - TK_CAPACITY) {
        Key *key = g_queue_pop_head(&held);
        uint16_t out[TK_CAPACITY];
        uint32_t code = key->keyval == IBUS_KEY_BackSpace ? 8 : key->keyval;
        int erase = 0, count = settings.vietnamese || settings.expand ? tk_key(code, false, false, &erase, out) : 0;
        g_free(key);
        if (count == TK_CONSUMED) continue;
        if (count == 0) {
            erase = code == 8;
            count = code != 8;
            out[0] = (uint16_t)code;
        }
        count = MAX(count, 0);
        remember(erase, out, count);
        by_key = FALSE;
        typed = 0;
        waiting_erase += MAX(erase - waiting_count, 0);
        waiting_count = MAX(waiting_count - erase, 0);
        memcpy(waiting + waiting_count, out, (size_t)count * sizeof *out);
        waiting_count += count;
    }
}

static gboolean pace(gpointer data) {
    TKeyEngine *self = data;
    timer = 0;
    take_in_held();
    if (waiting_erase) {
        --waiting_erase;
        last_edit = g_get_monotonic_time();
        stroke(&self->parent, IBUS_KEY_BackSpace, 14);
        key_down = FALSE;
        timer = g_timeout_add(PACE_MS, pace, self);
    } else if (waiting_count && key_down) {
        // The terminal of VS Code drops text that comes while a key is down.
        key_down = FALSE;
        ibus_engine_forward_key_event(&self->parent, IBUS_KEY_BackSpace, 14, IBUS_RELEASE_MASK);
        timer = g_timeout_add(LET_GO_MS, pace, self);
    } else if (waiting_count) {
        write_waiting(self);
        timer = g_timeout_add(PACE_MS, pace, self);
    } else release_keys(self);
    return G_SOURCE_REMOVE;
}

static gboolean look_again(gpointer data);

static void await(TKeyEngine *self, int what) {
    stop_timer();
    awaiting = what;
    waiting_since = g_get_monotonic_time();
    timer = g_timeout_add(ASK_MS, look_again, self);
}

// Soon at first, for an application that has to be asked every time, and then ever
// later: Firefox gives the old text while it is busy, and every question keeps it so.
static gboolean ask_again(TKeyEngine *self, int passed) {
    ask(self);
    timer = g_timeout_add((guint)MAX(passed, ASK_MS), look_again, self);
    return G_SOURCE_REMOVE;
}

static void erase_waiting(TKeyEngine *self) {
    erased = waiting_erase;
    odd = FALSE;
    await(self, GONE);
    for (; waiting_erase; --waiting_erase) stroke(&self->parent, IBUS_KEY_BackSpace, 14);
}

static gboolean go_on(gpointer data) {
    timer = 0;
    release_keys(data);
    return G_SOURCE_REMOVE;
}

static void letters_gone(TKeyEngine *self) {
    stop_timer();
    awaiting = NOTHING;
    write_waiting(self);
    if (self->prompt && !self->shell) {
        // Firefox also drops one of two texts that come together.
        timer = g_timeout_add(PACE_MS, go_on, self);
        return;
    }
    release_keys(self);
}

// GNOME Shell turns letters into bytes by the text before the caret, which stands
// after a selected completion, while Chrome counts the bytes before the selection.
// So this takes as many letters as have the right number of bytes.
static int letters_to_delete(int erase) {
    if (!selected || !reported || erase > before_count) return erase;
    char *old = g_utf16_to_utf8(before + before_count - erase, erase, NULL, NULL, NULL);
    const char *caret = g_utf8_offset_to_pointer(reported, reported_caret), *from = caret;
    glong bytes = old ? (glong)strlen(old) : 0;
    g_free(old);
    int letters = 0;
    for (; from > reported && caret - from < bytes; ++letters) from = g_utf8_prev_char(from);
    return caret - from == bytes ? letters : erase;
}

// Whether the last report has these letters `back` letters before the caret.
static gboolean shows(const uint16_t *letters, int count, int back) {
    if (!reported || (int)reported_caret < count + back) return FALSE;
    const char *at = g_utf8_offset_to_pointer(reported, (glong)reported_caret - back - count);
    for (int i = 0; i < count; ++i, at = g_utf8_next_char(at))
        if (g_utf8_get_char(at) != letters[i]) return FALSE;
    return TRUE;
}

// The key waited for an answer and is worked on now.
static void replay(TKeyEngine *self) {
    stop_timer();
    awaiting = NOTHING;
    Key *again = g_new(Key, 1);
    *again = cause;
    g_queue_push_head(&held, again);
    release_keys(self);
}

// Where GNOME Shell loses keys, a field must show its text for tKey to delete there.
// True if that is not known yet and the key has to wait for the answer.
static gboolean probe(TKeyEngine *self, const Key *key) {
    if (!keys_lost(self) || self->purpose == PURPOSE_TERMINAL) return FALSE;
    if (self->captures) {
        // Judged too early if the letters passed on as keys are there after all. Of
        // text from the preedit that says nothing: the terminal of VS Code keeps it.
        int apart = written - composing;
        if (composing && apart > 0 && shows(word, apart, 0)) {
            end_composing(self);
            self->captures = FALSE;
            self->agrees = TRUE;
        }
        return FALSE;
    }
    if (self->agrees || !written || !typed_letter(key) || shows(word, written, 0)) return FALSE;
    cause = *key;
    await(self, PROBE);
    ask(self);
    return TRUE;
}

// Deletes and writes in one step, which the application sees as one change.
static void delete_and_write(TKeyEngine *self) {
    stop_timer();
    awaiting = NOTHING;
    take_in_held();
    if (waiting_erase && selected && !self->shell) {
        // Backspace takes a selected completion away before any letter.
        ++waiting_erase;
        pace(self);
        return;
    }
    if (waiting_erase) {
        int letters = letters_to_delete(waiting_erase);
        ibus_engine_delete_surrounding_text(&self->parent, -letters, (guint)letters);
        if (!self->shell && self->prompt && waiting_count) {
            // Firefox now and then drops text that comes together with a deletion.
            erased = waiting_erase;
            waiting_erase = 0;
            await(self, GONE);
            return;
        }
    }
    waiting_erase = 0;
    write_waiting(self);
    release_keys(self);
}

static void word_seen(TKeyEngine *self) {
    if (keys_lost(self) || !self->shell) delete_and_write(self);
    else erase_waiting(self);
}

// The old word is no longer before the caret: the key starts a word of its own.
static void word_gone(TKeyEngine *self) {
    stop_timer();
    awaiting = NOTHING;
    waiting_count = waiting_erase = 0;
    forget_word();
    replay(self);
}

static gboolean look_again(gpointer data) {
    TKeyEngine *self = data;
    int passed = ms_since(waiting_since);
    gboolean known = before_seen && self->reports;
    if (awaiting == PROBE) {
        if (passed < PROBE_MS) return ask_again(self, passed);
        self->captures = TRUE;
        replay(self);
        return G_SOURCE_REMOVE;
    }
    if (awaiting == WHOLE) {
        if (!self->shell) {
            if (passed < DIRECT_MS) return G_SOURCE_CONTINUE;
            word_seen(self);
            return G_SOURCE_REMOVE;
        }
        // A key passed on may still be on its way, and will be reported.
        if (keys_lost(self) && self->agrees && !key_before && !answered
            && passed >= (waiting_since - edit_before < LATE_MS * 1000 ? TRUST_MS : FIRST_MS)) {
            word_seen(self);
            return G_SOURCE_REMOVE;
        }
        if (empty_untold(self) && self->agrees && passed >= PACE_MS) {
            word_seen(self);
            return G_SOURCE_REMOVE;
        }
        if (answered && self->agrees ? ms_since(edit_before) < LATE_MS : passed < (self->agrees ? REPORT_MS : FIRST_MS))
            return ask_again(self, passed);
        if (keys_lost(self) && !shows(before, before_count, 0)) {
            // It cannot be deleted, so the key stands for itself.
            self->captures = !self->agrees;
            word_gone(self);
        } else if (answered && self->agrees) word_gone(self);
        else {
            self->silent = !answered;
            word_seen(self);
        }
        // Both have dealt with the timer that is running here.
        return G_SOURCE_REMOVE;
    }
    if (!self->shell && route(self) == SURROUNDING && passed >= DIRECT_MS) {
        letters_gone(self);
        return G_SOURCE_REMOVE;
    }
    if (empty_untold(self)) {
        // After a pause the field may have been emptied. Then Backspace changes nothing.
        gboolean doubtful = known && self->tells_gone && !answered && pause_before >= FIRST_MS
            && (after_caret || caret_at > before_count - kept);
        if (passed < (doubtful ? FIRST_MS : PACE_MS * (erased + 2))) return G_SOURCE_CONTINUE;
        if (doubtful) word_gone(self);
        else letters_gone(self);
        return G_SOURCE_REMOVE;
    }
    if (passed <= (!known ? PACE_MS * erased : odd ? FIRST_MS : REPORT_MS))
        return known ? ask_again(self, passed) : G_SOURCE_CONTINUE;
    if (known && ++self->missed == 3) self->reports = FALSE;
    letters_gone(self);
    return G_SOURCE_REMOVE;
}

// The focus is leaving: write what is due now, and drop keys meant for later.
static void stop_pacing(TKeyEngine *self) {
    if (timer && (keys_lost(self) || (awaiting && !self->shell && route(self) == SURROUNDING))) {
        if (awaiting == PROBE) {
            uint16_t letter = (uint16_t)cause.keyval;
            commit(&self->parent, &letter, 1);
        }
        delete_and_write(self);
        return;
    }
    stop_timer();
    awaiting = NOTHING;
    for (; waiting_erase; --waiting_erase) stroke(&self->parent, IBUS_KEY_BackSpace, 14);
    write_waiting(self);
    g_queue_foreach(&held, (GFunc)(void (*)(void))g_free, NULL);
    g_queue_clear(&held);
}

static void replace(TKeyEngine *self, const Key *key, int erase, const uint16_t *units, int count) {
    IBusEngine *engine = &self->parent;
    memcpy(before, word, sizeof before);
    before_count = written;
    before_untouched = untouched;
    edit_before = last_edit;
    cause = *key;
    // An abbreviation can be longer than the last word. Then nothing is known.
    gboolean known = erase <= written && !self->captures;
    kept = known ? written - erase : 0;
    gboolean stale_before = stale;
    key_before = by_key;
    before_seen = known && written && !stale;
    answered = FALSE;
    remember(erase, units, count);
    by_key = FALSE;
    switch (route(self)) {
    case COMPOSE:
        if (!compose(self, erase, units, count)) {
            uint16_t letter = (uint16_t)key->keyval;
            forget_word();
            if (key->keyval != IBUS_KEY_BackSpace) compose(self, 0, &letter, 1);
        }
        break;
    case TERMINAL: {
        uint16_t batch[2 * TK_CAPACITY];
        for (int i = 0; i < erase; ++i) batch[i] = 0x7f;
        memcpy(batch + erase, units, (size_t)count * sizeof *units);
        commit(engine, batch, erase + count);
        break;
    }
    case BACKSPACE:
        memcpy(waiting, units, (size_t)count * sizeof *units);
        waiting_count = count;
        waiting_erase = erase;
        if (!self->shell) pace(self);
        else if (known && before_count && stale_before && !self->silent) {
            await(self, WHOLE);
            // After a key passed on, the report comes by itself.
            if (!key_before) ask(self);
        } else erase_waiting(self);
        if (!known) awaiting = PAUSE;
        break;
    default:
        // Firefox ignores the deletion of letters that it has not shown yet.
        memcpy(waiting, units, (size_t)count * sizeof *units);
        waiting_count = count;
        waiting_erase = erase;
        if (before_count && stale_before && (self->shell ? !self->silent : erase > 0)) {
            await(self, WHOLE);
            if (!key_before) ask(self);
        } else delete_and_write(self);
    }
}

static void change(TKeyEngine *self, gboolean *setting, gboolean value);

static void settle_doubt(TKeyEngine *self) {
    if (doubt == EMPTIED && (keys_lost(self) || empty_untold(self)) && self->holds) doubt = MOVED;
    if (doubt == EMPTIED) self->captures = TRUE;
    if (doubt == MOVED) {
        // Firefox tells only when the next key arrives: that letter starts a word.
        // Too late if the letter was a tone or mark and has edited the old word.
        uint16_t first = typed;
        forget_word();
        if (first) {
            uint16_t out[TK_CAPACITY];
            int erase = 0;
            if (tk_key(first, false, false, &erase, out) == 0) remember(0, &first, 1);
            else forget_word();
            if (written && shows(word, written, 0)) stale = FALSE;
        }
    }
    doubt = NONE;
}

static gboolean handle_key(TKeyEngine *self, const Key *key) {
    guint keyval = key->keyval, state = key->state;
    if (state & IBUS_RELEASE_MASK) return FALSE;
    guint held_down = state & (IBUS_CONTROL_MASK | IBUS_SHIFT_MASK | IBUS_MOD1_MASK | IBUS_MOD4_MASK | IBUS_SUPER_MASK);
    if (keyval == IBUS_KEY_space && held_down == (IBUS_CONTROL_MASK | IBUS_SHIFT_MASK)) {
        change(self, &settings.vietnamese, !settings.vietnamese);
        return TRUE;
    }
    if (keyval >= IBUS_KEY_Shift_L && keyval <= IBUS_KEY_Hyper_R) return FALSE;
    settle_doubt(self);
    seen_since_key = FALSE;
    if (protected_field(self) || (self->purpose == PURPOSE_TERMINAL || !(self->caps & IBUS_CAP_SURROUNDING_TEXT) ? password_asked() : FALSE)
        || !(settings.vietnamese || settings.expand)
        || state & (IBUS_CONTROL_MASK | IBUS_MOD1_MASK | IBUS_MOD4_MASK | IBUS_SUPER_MASK)) {
        end_before_key(self);
        forget_word();
        return FALSE;
    }
    if (probe(self, key)) return TRUE;
    guint code = keyval == IBUS_KEY_BackSpace ? 8 : keyval;
    if (code != 8 && (code < 32 || code > 126)) {
        // Enter, arrows, function keys: the word ends and the key passes.
        end_before_key(self);
        forget_word();
        return FALSE;
    }
    uint16_t out[TK_CAPACITY];
    int erase = 0;
    int count = tk_key(code, false, false, &erase, out);
    typed = g_ascii_isalnum((gchar)code) ? (uint16_t)code : 0;
    if (count == TK_CONSUMED) return TRUE;
    if (count == 0) {
        out[0] = (uint16_t)code;
        remember(code == 8, out, code != 8);
        by_key = TRUE;
        if (route(self) == COMPOSE) {
            // Space and punctuation are written together with the word they end.
            if (typed || composing) return compose(self, code == 8, out, code != 8);
            end_before_key(self);
            return FALSE;
        }
        if (code == 8 || route(self) == BACKSPACE || (self->shell && route(self) != TERMINAL)) return FALSE;
        commit(&self->parent, out, 1);
        return TRUE;
    }
    replace(self, key, erase, out, count > 0 ? count : 0);
    return TRUE;
}

static gboolean process_key(IBusEngine *engine, guint keyval, guint keycode, guint state) {
    Key key = { keyval, keycode, state };
    TKeyEngine *self = (TKeyEngine *)engine;
    // Other applications report right before the key.
    if (!self->shell && !by_key && written && last_report > last_edit && ms_since(last_report) >= AHEAD_MS) self->prompt = TRUE;
    if (!(state & IBUS_RELEASE_MASK)) key_down = TRUE;
    if (!timer) return handle_key(self, &key);
    // Through GNOME Shell a key would repeat until its release, so both wait.
    if (state & IBUS_RELEASE_MASK && (!self->shell || keys_lost(self))) return FALSE;
    if (keys_lost(self) && !plain(&key)) {
        if (awaiting == PROBE) replay(self);
        else delete_and_write(self);
        return handle_key(self, &key);
    }
    Key *later = g_new(Key, 1);
    *later = key;
    g_queue_push_tail(&held, later);
    return TRUE;
}

static void set_capabilities(IBusEngine *engine, guint caps) {
    TKeyEngine *self = (TKeyEngine *)engine;
    // A word is never continued by another route.
    // GNOME Shell adds one when the application first reports its text.
    if (self->caps != caps && !self->shell) forget_word();
    self->caps = caps;
}

static void set_content_type(IBusEngine *engine, guint purpose, guint hints) {
    (void)hints;
    TKeyEngine *self = (TKeyEngine *)engine;
    if (self->purpose != purpose) forget_word();
    self->purpose = purpose;
}

static IBusProperty *item(const char *key, IBusPropType type, const char *label, gboolean on, IBusPropList *sub) {
    return ibus_property_new(key, type, ibus_text_new_from_string(label), NULL, NULL, TRUE, TRUE,
        on ? PROP_STATE_CHECKED : PROP_STATE_UNCHECKED, sub);
}

// The menu under the keyboard indicator. GNOME Shell and the IBus panel show the
// symbol of "InputMode" as the indicator.
static IBusPropList *build_menu(void) {
    IBusPropList *methods = ibus_prop_list_new(), *menu = ibus_prop_list_new();
    ibus_prop_list_append(methods, item("Telex", PROP_TYPE_RADIO, "Telex", !settings.vni, NULL));
    ibus_prop_list_append(methods, item("VNI", PROP_TYPE_RADIO, "VNI", settings.vni, NULL));
    IBusProperty *mode = item("InputMode", PROP_TYPE_TOGGLE, "Tiếng Việt (Ctrl+Shift+Space)", settings.vietnamese, NULL);
    ibus_property_set_symbol(mode, ibus_text_new_from_static_string(settings.vietnamese ? "V" : "E"));
    ibus_prop_list_append(menu, mode);
    ibus_prop_list_append(menu, item("Method", PROP_TYPE_MENU, settings.vni ? "Kiểu gõ: VNI" : "Kiểu gõ: Telex", FALSE, methods));
    ibus_prop_list_append(menu, item("Modern", PROP_TYPE_TOGGLE, "Đặt dấu kiểu mới (hoà, thuý)", settings.modern, NULL));
    ibus_prop_list_append(menu, item("Expand", PROP_TYPE_TOGGLE, "Gõ tắt", settings.expand, NULL));
    ibus_prop_list_append(menu, item("Edit", PROP_TYPE_NORMAL, "Sửa danh sách gõ tắt…", FALSE, NULL));
    return menu;
}

// GNOME Shell takes a whole menu only once and then single items.
static void refresh_menu(IBusEngine *engine, IBusPropList *menu) {
    IBusProperty *one;
    for (guint i = 0; (one = ibus_prop_list_get(menu, i)); ++i) {
        IBusPropList *more = ibus_property_get_sub_props(one);
        if (more) refresh_menu(engine, more);
        ibus_engine_update_property(engine, one);
    }
}

static void change(TKeyEngine *self, gboolean *setting, gboolean value) {
    end_composing(self);
    if (*setting != value) {
        *setting = value;
        forget_word();
        apply_settings();
        save_settings();
    }
    IBusPropList *menu = g_object_ref_sink(build_menu());
    refresh_menu(&self->parent, menu);
    g_object_unref(menu);
}

static void menu_chosen(IBusEngine *engine, const gchar *name, guint state) {
    TKeyEngine *self = (TKeyEngine *)engine;
    gboolean on = state == PROP_STATE_CHECKED;
    if (!strcmp(name, "InputMode")) change(self, &settings.vietnamese, on);
    else if (!strcmp(name, "Modern")) change(self, &settings.modern, on);
    else if (!strcmp(name, "Expand")) change(self, &settings.expand, on);
    else if (!strcmp(name, "Telex") && on) change(self, &settings.vni, FALSE);
    else if (!strcmp(name, "VNI") && on) change(self, &settings.vni, TRUE);
    else if (!strcmp(name, "Edit")) {
        open_abbreviations();
        change(self, &settings.expand, TRUE);
    }
}

static guint reload;
static gboolean reload_abbreviations(gpointer data) {
    (void)data;
    reload = 0;
    forget_word();
    apply_settings();
    return G_SOURCE_REMOVE;
}

// Editors save in several steps, so wait for them to finish.
static void abbreviations_changed(GFileMonitor *monitor, GFile *file, GFile *other, GFileMonitorEvent event, gpointer data) {
    (void)monitor; (void)file; (void)other; (void)event; (void)data;
    if (reload) g_source_remove(reload);
    reload = g_timeout_add(300, reload_abbreviations, NULL);
}

static void focus_in(IBusEngine *engine) {
    ibus_engine_register_properties(engine, build_menu());
    TKeyEngine *self = (TKeyEngine *)engine;
    self->reports = TRUE;
    self->missed = 0;
    self->silent = self->agrees = self->tells_gone = self->holds = self->captures = self->prompt = selected = FALSE;
    composing = caret_at = after_caret = 0;
    g_clear_pointer(&reported, g_free);
    forget_word();
    // Asking once tells the client that surrounding text is wanted.
    ibus_engine_get_surrounding_text(engine, NULL, NULL, NULL);
}

static void leave(IBusEngine *engine) {
    stop_pacing((TKeyEngine *)engine);
    composing = 0;
    forget_word();
}

static void focus_in_id(IBusEngine *engine, const gchar *path, const gchar *client, gpointer data) {
    (void)path; (void)data;
    TKeyEngine *self = (TKeyEngine *)engine;
    self->wayland = g_strcmp0(client, "wayland") == 0;
    self->shell = self->wayland || g_strcmp0(client, "gnome-shell") == 0;
    focus_in(engine);
}

static void focus_out_id(IBusEngine *engine, const gchar *path, gpointer data) {
    (void)path; (void)data;
    leave(engine);
}

// From 1.5.27 on, IBus says who the client is if asked. This looks for it when
// running, so that one build serves older versions too.
static IBusEngine *create(IBusFactory *factory, const gchar *name, gpointer data) {
    (void)data;
    static int count;
    char path[64];
    g_snprintf(path, sizeof path, "/org/freedesktop/IBus/Engine/tKey/%d", ++count);
    if (!shell_version) find_shell_version();
    GType type = tkey_engine_get_type();
    GObjectClass *klass = g_type_class_ref(type);
    gboolean named = g_object_class_find_property(klass, "has-focus-id") != NULL;
    g_type_class_unref(klass);
    IBusEngine *engine = g_object_new(type, "engine-name", name, "object-path", path, "connection",
        ibus_service_get_connection((IBusService *)factory), named ? "has-focus-id" : NULL, TRUE, NULL);
    if (named) {
        g_signal_connect(engine, "focus-in-id", G_CALLBACK(focus_in_id), NULL);
        g_signal_connect(engine, "focus-out-id", G_CALLBACK(focus_out_id), NULL);
    }
    return engine;
}

static void enable(IBusEngine *engine) {
    forget_word();
    ibus_engine_get_surrounding_text(engine, NULL, NULL, NULL);
}

static void client_reset(IBusEngine *engine) {
    const TKeyEngine *self = (TKeyEngine *)engine;
    // On a busy computer the answer takes longer. Firefox gives it to a deletion too.
    if (since_edit() <= (self->prompt ? DIRECT_MS : ECHO_MS) || (self->prompt && awaiting)) return;
    composing = 0;
    forget_word();
}

// Whether the first count letters of the word end `back` letters before the caret.
static gboolean word_at(const gunichar *left, const uint16_t *word, int caret, int count, int back) {
    int start = caret - back - count;
    if (start < 0) return FALSE;
    for (int i = 0; i < count; ++i)
        if (left[start + i] != word[i]) return FALSE;
    return TRUE;
}

// The caret may have moved, or a page may have emptied its field, without a
// reset. Then the word before the caret is not the one tKey wrote, and must not
// be edited as if it were.
static void surrounding(IBusEngine *engine, IBusText *text, guint cursor, guint anchor) {
    IBUS_ENGINE_CLASS(tkey_engine_parent_class)->set_surrounding_text(engine, text, cursor, anchor);
    TKeyEngine *self = (TKeyEngine *)engine;
    glong length = 0;
    const char *all = ibus_text_get_text(text);
    gunichar *left = g_utf8_to_ucs4_fast(all, -1, &length);
    if (self->shell && !self->wayland && shell_version < CARET_IN_LETTERS) {
        cursor = (guint)g_utf8_strlen(all, (gssize)MIN(cursor, strlen(all)));
        anchor = (guint)g_utf8_strlen(all, (gssize)MIN(anchor, strlen(all)));
    }
    int caret = (int)MIN(MIN(cursor, anchor), (guint)length);
    int after = (int)length - caret;
    int was_at = caret_at;
    // Firefox in KDE tells how things were before the key. Whether the field shows
    // the letter is then found out by asking.
    gboolean still_empty = keys_lost(self) && !length && !caret_at && !after_caret;
    selected = cursor != anchor;
    g_free(reported);
    reported = g_strdup(all);
    reported_caret = MIN(cursor, (guint)length);
    self->silent = FALSE;
    if (awaiting == PROBE) {
        g_free(left);
        if (!shows(word, written, 0)) return;
        self->agrees = TRUE;
        stale = FALSE;
        replay(self);
        return;
    }
    if (awaiting) {
        gboolean whole = awaiting != PAUSE && !before_seen && word_at(left, before, caret, before_count, 0);
        // LibreOffice leaves out a space at the end, so the caret can be further left.
        int expected = caret_at - (before_count - kept);
        gboolean gone = awaiting == GONE && before_seen && (caret == expected || (!kept && caret < expected))
            && word_at(left, before, caret, kept, 0);
        if (awaiting == GONE && !self->shell && route(self) == SURROUNDING) {
            // Halfway the caret has moved already and the letters are still there.
            gboolean there = erased <= before_count && caret + erased <= length
                && word_at(left, before + before_count - erased, caret + erased, erased, 0);
            g_free(left);
            if (!there) letters_gone(self);
            return;
        }
        // Text from before the last edit, still on its way.
        gboolean late = ms_since(edit_before) < SETTLED_MS;
        if (caret && ms_since(edit_before) < LATE_MS)
            for (int back = 0; !late && back <= TK_CAPACITY; ++back) late = word_at(left, before, caret, before_untouched, back);
        g_free(left);
        answered = TRUE;
        if (whole) {
            before_seen = self->agrees = TRUE;
            caret_at = caret;
            after_caret = after;
            if (awaiting == WHOLE) word_seen(self);
        } else if (awaiting == WHOLE) {
            if (self->shell && self->agrees && !late) word_gone(self);
        } else if (gone) {
            self->reports = self->tells_gone = TRUE;
            self->missed = 0;
            letters_gone(self);
        } else if (before_seen && caret <= expected) odd = TRUE;
        else if (before_seen && after < after_caret) {
            // The first Backspace went to a completion selected after the caret.
            after_caret = after;
            stroke(engine, IBUS_KEY_BackSpace, 14);
        }
        return;
    }
    caret_at = caret;
    after_caret = after;
    last_report = g_get_monotonic_time();
    if (!written || timer || composing) {
        g_free(left);
        return;
    }
    gboolean settled = since_edit() >= SETTLED_MS;
    gboolean same = word_at(left, word, caret, written, 0);
    // The letter was there and is gone without another key: the field hands keys
    // to something else, as Google Docs and terminals in web pages do. What such a
    // field holds says nothing about the text. An application that reports only
    // before each key never shows the letter at all.
    // Where nothing is told of an empty field, each letter then appears alone.
    gboolean alone = empty_untold(self) && written > 1 && typed && length == 1 && left[0] == typed;
    if (!same && !settled && (alone || (seen_since_key ? caret < was_at : !length && !self->agrees && !still_empty))) doubt = EMPTIED;
    else if (same && written > 1) {
        self->captures = FALSE;
        self->holds = TRUE;
    }
    if (same || (typed && caret && left[caret - 1] == typed)) seen_since_key = TRUE;
    if (same) {
        untouched = written;
        stale = FALSE;
        self->agrees = TRUE;
        doubt = NONE;
    }
    for (int back = 0; !same && !settled && back <= TK_CAPACITY; ++back)
        same = word_at(left, word, caret, untouched, back);
    g_free(left);
    if (same && doubt == MOVED) doubt = NONE;
    if (same || self->captures || doubt == EMPTIED) return;
    if (settled) forget_word();
    else doubt = MOVED;
}

static void tkey_engine_init(TKeyEngine *self) {
    // Older IBus does not name the client: take every one on GNOME Wayland for it.
    // GNOME Shell 42 hides the kind of session and desktop from IBus.
    self->shell = shell_version && g_getenv("WAYLAND_DISPLAY");
}

static void tkey_engine_class_init(TKeyEngineClass *klass) {
    IBusEngineClass *base = IBUS_ENGINE_CLASS(klass);
    base->process_key_event = process_key;
    base->set_capabilities = set_capabilities;
    base->set_content_type = set_content_type;
    base->focus_in = focus_in;
    base->property_activate = menu_chosen;
    base->focus_out = leave;
    base->reset = client_reset;
    base->set_surrounding_text = surrounding;
    base->enable = enable;
    base->disable = leave;
}

static void stopped(IBusBus *bus, gpointer data) {
    (void)bus; (void)data;
    ibus_quit();
}

int main(int argc, char **argv) {
    const char *how = g_getenv("TKEY_ERASE");
    // For an application that is judged wrongly.
    if (how)
        chosen = !strcmp(how, "surrounding") ? SURROUNDING : !strcmp(how, "terminal") ? TERMINAL
            : !strcmp(how, "backspace") ? BACKSPACE : AUTO;
    load_settings();
    apply_settings();
    ibus_init();
    IBusBus *bus = ibus_bus_new();
    if (!ibus_bus_is_connected(bus)) {
        fprintf(stderr, "tKey: IBus is not running\n");
        return 1;
    }
    g_signal_connect(bus, "disconnected", G_CALLBACK(stopped), NULL);
    IBusFactory *factory = ibus_factory_new(ibus_bus_get_connection(bus));
    g_signal_connect(factory, "create-engine", G_CALLBACK(create), NULL);
    char *folder = config_path(NULL), *path = config_path("gotat.txt");
    g_mkdir_with_parents(folder, 0700);
    GFile *list = g_file_new_for_path(path);
    GFileMonitor *monitor = g_file_monitor_file(list, G_FILE_MONITOR_WATCH_MOVES, NULL, NULL);
    if (monitor) g_signal_connect(monitor, "changed", G_CALLBACK(abbreviations_changed), NULL);
    if (argc > 1 && !strcmp(argv[1], "--ibus"))
        ibus_bus_request_name(bus, "org.freedesktop.IBus.tKey", 0);
    ibus_main();
    return 0;
}
