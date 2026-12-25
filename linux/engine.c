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
#include <ibus.h>
#include <stdio.h>
#include <string.h>
#include "tkey.h"
#include "settings.h"
#include "terminal.h"

typedef enum { AUTO, SURROUNDING, TERMINAL, BACKSPACE } Erase;

typedef struct {
    IBusEngine parent;
    guint purpose;
    guint caps;
    gboolean reports; // It reports the text after a Backspace.
    int missed;       // Reports that should have come and did not.
    gboolean silent;  // It did not answer the last question.
    gboolean agrees;  // It has reported text that tKey wrote, so it is believed.
    gboolean captures; // Its field is only a catcher for keys and empties itself.
    gboolean shell;   // GNOME Shell passes everything on to the application.
} TKeyEngine;
typedef struct { IBusEngineClass parent; } TKeyEngineClass;
G_DEFINE_TYPE(TKeyEngine, tkey_engine, IBUS_TYPE_ENGINE)

// IBUS_INPUT_PURPOSE_TERMINAL, which older headers do not have.
#define PURPOSE_TERMINAL 10

static Erase chosen = AUTO;

// What tKey has written of the current word, to recognise it in the text the
// application reports. Cleared with the word.
static uint16_t word[64];
static int written;
static gint64 last_edit;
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

static void forget_word(void) {
    tk_reset();
    written = untouched = typed = 0;
}

static void remember(int erase, const uint16_t *units, int count) {
    if (since_edit() >= SETTLED_MS) untouched = written;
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

static void commit(IBusEngine *engine, const uint16_t *units, int count) {
    char *text = g_utf16_to_utf8(units, count, NULL, NULL, NULL);
    if (!text) return;
    ibus_engine_commit_text(engine, ibus_text_new_from_string(text));
    g_free(text);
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
typedef struct { guint keyval, keycode, state; } Key;
static GQueue held = G_QUEUE_INIT;
static uint16_t waiting[4 * TK_CAPACITY];
static int waiting_count, waiting_erase;
static guint timer;
// The application has seen a key go down since tKey last let one go.
static gboolean key_down;

// What is waited for: the report of the whole old word, and then of its letters
// being gone. In PAUSE nothing is known of the text and time alone decides.
static enum { NOTHING, WHOLE, GONE, PAUSE } awaiting;
static gint64 waiting_since, edit_before;
static Key cause;
static uint16_t before[G_N_ELEMENTS(word)];
static int before_count, before_untouched, kept, erased;
static gboolean before_seen, answered;
// The letters are gone, but the text looks different from what was expected.
static gboolean odd;
// The last report: the caret, whether text is selected, and how much follows.
static int caret_at, after_caret;
static gboolean selected;

static gboolean handle_key(TKeyEngine *self, const Key *key);

static int ms_since(gint64 then) {
    return (int)MIN((g_get_monotonic_time() - then) / 1000, G_MAXINT);
}

// Firefox and LibreOffice keep the report of text they were given until something
// else happens. An empty commit writes nothing and makes them report.
static void ask(TKeyEngine *self) {
    if (!selected) ibus_engine_commit_text(&self->parent, ibus_text_new_from_static_string(""));
}

static void stop_timer(void) {
    if (timer) g_source_remove(timer);
    timer = 0;
}

static gboolean pace(gpointer data);

// A letter or Backspace without Ctrl, Alt or Super.
static gboolean plain(const Key *key) {
    return !(key->state & (IBUS_RELEASE_MASK | IBUS_CONTROL_MASK | IBUS_MOD1_MASK | IBUS_MOD4_MASK | IBUS_SUPER_MASK))
        && (key->keyval == IBUS_KEY_BackSpace || (key->keyval >= 32 && key->keyval < 127));
}

static void release_keys(TKeyEngine *self) {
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

// Soon at first, for an application that has to be asked every time.
static gboolean ask_again(TKeyEngine *self, int passed) {
    ask(self);
    timer = g_timeout_add(passed < PACE_MS ? ASK_MS : PACE_MS, look_again, self);
    return G_SOURCE_REMOVE;
}

static void erase_waiting(TKeyEngine *self) {
    erased = waiting_erase;
    odd = FALSE;
    await(self, GONE);
    for (; waiting_erase; --waiting_erase) stroke(&self->parent, IBUS_KEY_BackSpace, 14);
}

static void letters_gone(TKeyEngine *self) {
    stop_timer();
    awaiting = NOTHING;
    write_waiting(self);
    release_keys(self);
}

// The old word is no longer before the caret: the key starts a word of its own.
static void word_gone(TKeyEngine *self) {
    stop_timer();
    awaiting = NOTHING;
    waiting_count = waiting_erase = 0;
    forget_word();
    Key *again = g_new(Key, 1);
    *again = cause;
    g_queue_push_head(&held, again);
    release_keys(self);
}

static gboolean look_again(gpointer data) {
    TKeyEngine *self = data;
    int passed = ms_since(waiting_since);
    gboolean known = before_seen && self->reports;
    if (awaiting == WHOLE) {
        if (answered && self->agrees ? ms_since(edit_before) < LATE_MS : passed < (self->agrees ? REPORT_MS : FIRST_MS))
            return ask_again(self, passed);
        if (answered && self->agrees) word_gone(self);
        else {
            self->silent = !answered;
            erase_waiting(self);
        }
        // Both have dealt with the timer that is running here.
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
    gboolean stale_before = stale, by_key_before = by_key;
    before_seen = known && written && !stale;
    answered = FALSE;
    remember(erase, units, count);
    by_key = FALSE;
    switch (route(self)) {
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
            if (!by_key_before) ask(self);
        } else erase_waiting(self);
        if (!known) awaiting = PAUSE;
        break;
    default:
        if (erase) ibus_engine_delete_surrounding_text(engine, -erase, erase);
        if (count) commit(engine, units, count);
    }
}

static void change(TKeyEngine *self, gboolean *setting, gboolean value);

static gboolean handle_key(TKeyEngine *self, const Key *key) {
    guint keyval = key->keyval, state = key->state;
    if (state & IBUS_RELEASE_MASK) return FALSE;
    guint held_down = state & (IBUS_CONTROL_MASK | IBUS_SHIFT_MASK | IBUS_MOD1_MASK | IBUS_MOD4_MASK | IBUS_SUPER_MASK);
    if (keyval == IBUS_KEY_space && held_down == (IBUS_CONTROL_MASK | IBUS_SHIFT_MASK)) {
        change(self, &settings.vietnamese, !settings.vietnamese);
        return TRUE;
    }
    if (keyval >= IBUS_KEY_Shift_L && keyval <= IBUS_KEY_Hyper_R) return FALSE;
    seen_since_key = FALSE;
    if (protected_field(self) || (self->purpose == PURPOSE_TERMINAL || !(self->caps & IBUS_CAP_SURROUNDING_TEXT) ? password_asked() : FALSE)
        || !(settings.vietnamese || settings.expand)
        || state & (IBUS_CONTROL_MASK | IBUS_MOD1_MASK | IBUS_MOD4_MASK | IBUS_SUPER_MASK)) {
        forget_word();
        return FALSE;
    }
    guint code = keyval == IBUS_KEY_BackSpace ? 8 : keyval;
    if (code != 8 && (code < 32 || code > 126)) {
        // Enter, arrows, function keys: the word ends and the key passes.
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
        if (code == 8 || route(self) == BACKSPACE) return FALSE;
        commit(&self->parent, out, 1);
        return TRUE;
    }
    replace(self, key, erase, out, count > 0 ? count : 0);
    return TRUE;
}

static gboolean process_key(IBusEngine *engine, guint keyval, guint keycode, guint state) {
    Key key = { keyval, keycode, state };
    TKeyEngine *self = (TKeyEngine *)engine;
    if (!(state & IBUS_RELEASE_MASK)) key_down = TRUE;
    if (!timer) return handle_key(self, &key);
    // Through GNOME Shell a key would repeat until its release, so both wait.
    if (state & IBUS_RELEASE_MASK && !self->shell) return FALSE;
    Key *later = g_new(Key, 1);
    *later = key;
    g_queue_push_tail(&held, later);
    return TRUE;
}

static void set_capabilities(IBusEngine *engine, guint caps) {
    TKeyEngine *self = (TKeyEngine *)engine;
    // A word is never continued by another route.
    if (self->caps != caps) forget_word();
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
    self->silent = self->agrees = self->captures = selected = FALSE;
    forget_word();
    // Asking once tells the client that surrounding text is wanted.
    ibus_engine_get_surrounding_text(engine, NULL, NULL, NULL);
}

static void leave(IBusEngine *engine) {
    stop_pacing((TKeyEngine *)engine);
    forget_word();
}

static void focus_in_id(IBusEngine *engine, const gchar *path, const gchar *client, gpointer data) {
    (void)path; (void)data;
    ((TKeyEngine *)engine)->shell = g_strcmp0(client, "gnome-shell") == 0;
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
    (void)engine;
    if (since_edit() > ECHO_MS) forget_word();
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
    gunichar *left = g_utf8_to_ucs4_fast(ibus_text_get_text(text), -1, &length);
    int caret = (int)MIN(MIN(cursor, anchor), (guint)length);
    int after = (int)length - caret;
    int was_at = caret_at;
    selected = cursor != anchor;
    self->silent = FALSE;
    if (awaiting) {
        gboolean whole = awaiting != PAUSE && !before_seen && word_at(left, before, caret, before_count, 0);
        // LibreOffice leaves out a space at the end, so the caret can be further left.
        int expected = caret_at - (before_count - kept);
        gboolean gone = awaiting == GONE && before_seen && (caret == expected || (!kept && caret < expected))
            && word_at(left, before, caret, kept, 0);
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
            if (awaiting == WHOLE) erase_waiting(self);
        } else if (awaiting == WHOLE) {
            if (self->agrees && !late) word_gone(self);
        } else if (gone) {
            self->reports = TRUE;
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
    if (!written || timer) {
        g_free(left);
        return;
    }
    gboolean settled = since_edit() >= SETTLED_MS;
    gboolean same = word_at(left, word, caret, written, 0);
    // The letter was there and is gone without another key: the field hands keys
    // to something else, as Google Docs and terminals in web pages do. What such a
    // field holds says nothing about the text. An application that reports only
    // before each key never shows the letter at all.
    if (!same && !settled && (seen_since_key ? caret < was_at : !length && !self->agrees)) self->captures = TRUE;
    else if (same && written > 1) self->captures = FALSE;
    if (same || (typed && caret && left[caret - 1] == typed)) seen_since_key = TRUE;
    if (same) {
        untouched = written;
        stale = FALSE;
        self->agrees = TRUE;
    }
    for (int back = 0; !same && !settled && back <= TK_CAPACITY; ++back)
        same = word_at(left, word, caret, untouched, back);
    g_free(left);
    if (same || self->captures) return;
    // Firefox tells only when the next key arrives: that letter starts a word.
    // Too late if the letter was a tone or mark and has edited the old word.
    uint16_t first = settled ? 0 : typed;
    forget_word();
    if (first) {
        uint16_t out[TK_CAPACITY];
        int erase = 0;
        if (tk_key(first, false, false, &erase, out) == 0) remember(0, &first, 1);
        else forget_word();
    }
}

static void tkey_engine_init(TKeyEngine *self) {
    // Older IBus does not name the client: take every one on GNOME Wayland for it.
    const char *session = g_getenv("XDG_SESSION_TYPE"), *desktop = g_getenv("XDG_CURRENT_DESKTOP");
    self->shell = !g_strcmp0(session, "wayland") && desktop && strstr(desktop, "GNOME");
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
