// SPDX-License-Identifier: GPL-2.0-or-later
// Vietnamese input for IBus without a preedit: every letter goes straight into
// the application, and a letter that changes is erased and written again.
//
// How the old letters are erased depends on the application:
//   surrounding  it lets an input method delete text next to the caret. Letters
//                are committed too, so that everything arrives by one route.
//   terminal     it passes committed text on to a program, for which DEL erases:
//                both go in one commit. Terminals may claim surrounding text and
//                then ignore the deletion, so this is decided first.
//   backspace    neither, or GNOME Shell stands in between: up to GNOME 47 the
//                whole session ends when an input method deletes more letters
//                than the application has reported. Backspace is sent as a key,
//                which committed text can overtake. So the text waits until the
//                application reports the letters gone, or a moment if it does
//                not report, and keys typed meanwhile wait too.
#include <ibus.h>
#include <stdio.h>
#include <string.h>
#include "tkey.h"

typedef enum { AUTO, SURROUNDING, TERMINAL, BACKSPACE } Erase;

typedef struct {
    IBusEngine parent;
    guint purpose;
    guint caps;
    gboolean reports; // It has been seen to report the text after a Backspace.
    int missed;       // Reports that should have come and did not.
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

// Firefox resets the input method within 2 ms of every edit tKey makes. A reset
// that close to an edit is an answer to it and not the user moving away.
#define ECHO_MS 40
// Text reported sooner than this after an edit may be from before it, or from
// halfway: old letters gone, new ones not there yet.
#define SETTLED_MS 150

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
    if (self->shell) return BACKSPACE;
    return self->caps & IBUS_CAP_SURROUNDING_TEXT ? SURROUNDING : BACKSPACE;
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
#define WHOLE_MS 100
#define GONE_MS 300
typedef struct { guint keyval, keycode, state; } Key;
static GQueue held = G_QUEUE_INIT;
static uint16_t waiting[TK_CAPACITY];
static int waiting_count, waiting_erase;
static guint timer;

// What is waited for: the report of the whole old word, so that an earlier look
// of the text is not taken for the letters being gone, and then that they are.
static enum { NOTHING, WHOLE, GONE } awaiting;
static uint16_t before[G_N_ELEMENTS(word)];
static int before_count;
static gboolean before_seen;
// The last report: the caret, and how much text follows it.
static int caret_at, after_caret;

static gboolean handle_key(TKeyEngine *self, const Key *key);

static void release_keys(TKeyEngine *self) {
    while (!timer && !g_queue_is_empty(&held)) {
        Key *key = g_queue_pop_head(&held);
        if (!handle_key(self, key))
            ibus_engine_forward_key_event(&self->parent, key->keyval, key->keycode, key->state);
        g_free(key);
    }
}

static void write_waiting(TKeyEngine *self) {
    last_edit = g_get_monotonic_time();
    if (waiting_count) commit(&self->parent, waiting, waiting_count);
    waiting_count = 0;
}

static gboolean pace(gpointer data) {
    TKeyEngine *self = data;
    timer = 0;
    if (waiting_erase) {
        --waiting_erase;
        last_edit = g_get_monotonic_time();
        stroke(&self->parent, IBUS_KEY_BackSpace, 14);
        timer = g_timeout_add(PACE_MS, pace, self);
    } else if (waiting_count) {
        write_waiting(self);
        timer = g_timeout_add(PACE_MS, pace, self);
    } else release_keys(self);
    return G_SOURCE_REMOVE;
}

static gboolean no_report(gpointer data);

static void erase_waiting(TKeyEngine *self) {
    awaiting = GONE;
    // Firefox keeps the report of text it was given until the next key, and then
    // tells nothing of these Backspaces: only a word it has reported is waited for.
    timer = g_timeout_add(self->reports && before_seen ? GONE_MS : PACE_MS * (waiting_erase + 1), no_report, self);
    for (; waiting_erase; --waiting_erase) stroke(&self->parent, IBUS_KEY_BackSpace, 14);
}

static void letters_gone(TKeyEngine *self) {
    awaiting = NOTHING;
    write_waiting(self);
    release_keys(self);
}

static gboolean no_report(gpointer data) {
    TKeyEngine *self = data;
    timer = 0;
    if (awaiting == WHOLE) {
        erase_waiting(self);
        return G_SOURCE_REMOVE;
    }
    if (self->reports && before_seen && ++self->missed == 3) self->reports = FALSE;
    letters_gone(self);
    return G_SOURCE_REMOVE;
}

// The focus is leaving: write what is due now, and drop keys meant for later.
static void stop_pacing(TKeyEngine *self) {
    if (timer) g_source_remove(timer);
    timer = 0;
    awaiting = NOTHING;
    for (; waiting_erase; --waiting_erase) stroke(&self->parent, IBUS_KEY_BackSpace, 14);
    write_waiting(self);
    g_queue_foreach(&held, (GFunc)(void (*)(void))g_free, NULL);
    g_queue_clear(&held);
}

static void replace(TKeyEngine *self, int erase, const uint16_t *units, int count) {
    IBusEngine *engine = &self->parent;
    memcpy(before, word, sizeof before);
    before_count = written;
    gboolean stale_before = stale, by_key_before = by_key;
    before_seen = written && !stale;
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
        if (!count || !self->shell) pace(self);
        else if (self->reports && stale_before && by_key_before) {
            awaiting = WHOLE;
            timer = g_timeout_add(WHOLE_MS, no_report, self);
        } else erase_waiting(self);
        break;
    default:
        if (erase) ibus_engine_delete_surrounding_text(engine, -erase, erase);
        if (count) commit(engine, units, count);
    }
}

static gboolean handle_key(TKeyEngine *self, const Key *key) {
    guint keyval = key->keyval, state = key->state;
    if (state & IBUS_RELEASE_MASK) return FALSE;
    if (keyval >= IBUS_KEY_Shift_L && keyval <= IBUS_KEY_Hyper_R) return FALSE;
    if (protected_field(self)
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
    replace(self, erase, out, count > 0 ? count : 0);
    return TRUE;
}

static gboolean process_key(IBusEngine *engine, guint keyval, guint keycode, guint state) {
    Key key = { keyval, keycode, state };
    if (!timer) return handle_key((TKeyEngine *)engine, &key);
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

static void focus_in(IBusEngine *engine) {
    ((TKeyEngine *)engine)->reports = FALSE;
    ((TKeyEngine *)engine)->missed = 0;
    forget_word();
    // Asking once tells the client that surrounding text is wanted.
    ibus_engine_get_surrounding_text(engine, NULL, NULL, NULL);
}

#if IBUS_CHECK_VERSION(1, 5, 27)
static void focus_in_id(IBusEngine *engine, const gchar *path, const gchar *client) {
    (void)path;
    ((TKeyEngine *)engine)->shell = g_strcmp0(client, "gnome-shell") == 0;
    focus_in(engine);
}

// Without has-focus-id, IBus does not say who the client is.
static IBusEngine *create(IBusFactory *factory, const gchar *name, gpointer data) {
    (void)data;
    static int count;
    char path[64];
    g_snprintf(path, sizeof path, "/org/freedesktop/IBus/Engine/tKey/%d", ++count);
    return g_object_new(tkey_engine_get_type(), "engine-name", name, "object-path", path, "connection",
        ibus_service_get_connection((IBusService *)factory), "has-focus-id", TRUE, NULL);
}
#endif

static void enable(IBusEngine *engine) {
    forget_word();
    ibus_engine_get_surrounding_text(engine, NULL, NULL, NULL);
}

static void leave(IBusEngine *engine) {
    stop_pacing((TKeyEngine *)engine);
    forget_word();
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
    if (awaiting) {
        int kept = written - waiting_count;
        gboolean whole = !before_seen && word_at(left, before, caret, before_count, 0);
        gboolean gone = awaiting == GONE && before_seen && caret == caret_at - (before_count - kept)
            && word_at(left, word, caret, kept, 0);
        g_free(left);
        if (whole) {
            before_seen = TRUE;
            caret_at = caret;
            after_caret = after;
            if (awaiting == WHOLE) {
                g_source_remove(timer);
                erase_waiting(self);
            }
        } else if (gone) {
            g_source_remove(timer);
            timer = 0;
            self->reports = TRUE;
            self->missed = 0;
            letters_gone(self);
        } else if (before_seen && after < after_caret) {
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
    if (same) {
        untouched = written;
        stale = FALSE;
    }
    for (int back = 0; !same && !settled && back <= TK_CAPACITY; ++back)
        same = word_at(left, word, caret, untouched, back);
    g_free(left);
    if (same) return;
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
#if IBUS_CHECK_VERSION(1, 5, 27)
    base->focus_in_id = focus_in_id;
#endif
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
    const char *method = g_getenv("TKEY_METHOD");
    // For an application that is judged wrongly.
    if (how)
        chosen = !strcmp(how, "surrounding") ? SURROUNDING : !strcmp(how, "terminal") ? TERMINAL
            : !strcmp(how, "backspace") ? BACKSPACE : AUTO;
    tk_configure(method && !strcmp(method, "vni"), false, false);
    tk_options(true, false);
    ibus_init();
    IBusBus *bus = ibus_bus_new();
    if (!ibus_bus_is_connected(bus)) {
        fprintf(stderr, "tKey: IBus is not running\n");
        return 1;
    }
    g_signal_connect(bus, "disconnected", G_CALLBACK(stopped), NULL);
    IBusFactory *factory = ibus_factory_new(ibus_bus_get_connection(bus));
#if IBUS_CHECK_VERSION(1, 5, 27)
    g_signal_connect(factory, "create-engine", G_CALLBACK(create), NULL);
#else
    ibus_factory_add_engine(factory, "tkey", tkey_engine_get_type());
#endif
    if (argc > 1 && !strcmp(argv[1], "--ibus"))
        ibus_bus_request_name(bus, "org.freedesktop.IBus.tKey", 0);
    ibus_main();
    return 0;
}
