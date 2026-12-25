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
//   backspace    neither. Backspace is sent as a key. Keys and committed text can
//                overtake each other, so the text waits a moment, and so do keys
//                typed meanwhile.
#include <ibus.h>
#include <stdio.h>
#include <string.h>
#include "tkey.h"

typedef enum { AUTO, SURROUNDING, TERMINAL, BACKSPACE } Erase;

typedef struct {
    IBusEngine parent;
    guint purpose;
    guint caps;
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

// Firefox resets the input method within 2 ms of every edit tKey makes. A reset
// that close to an edit is an answer to it and not the user moving away.
#define ECHO_MS 40
// Text reported sooner than this after an edit may be from before it.
#define SETTLED_MS 150

static int since_edit(void) {
    gint64 ms = (g_get_monotonic_time() - last_edit) / 1000;
    return ms > G_MAXINT ? G_MAXINT : (int)ms;
}

static void forget_word(void) {
    tk_reset();
    written = 0;
}

static void remember(int erase, const uint16_t *units, int count) {
    last_edit = g_get_monotonic_time();
    written = erase < written ? written - erase : 0;
    for (int i = 0; i < count; ++i) {
        gboolean ends = units[i] < 128 && !g_ascii_isalnum((gchar)units[i]);
        if (ends || written == G_N_ELEMENTS(word)) written = 0;
        if (!ends) word[written++] = units[i];
    }
}

static Erase route(const TKeyEngine *self) {
    if (chosen != AUTO) return chosen;
    if (self->purpose == PURPOSE_TERMINAL) return TERMINAL;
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

// The backspace route. One step each PACE_MS: every Backspace by itself, since the
// bridge to old X applications loses one of two in a row, then the text, then
// the keys typed meanwhile, in order.
#define PACE_MS 20
typedef struct { guint keyval, keycode, state; } Key;
static GQueue held = G_QUEUE_INIT;
static uint16_t waiting[TK_CAPACITY];
static int waiting_count, waiting_erase;
static guint timer;

static gboolean handle_key(TKeyEngine *self, const Key *key);

static gboolean pace(gpointer data) {
    TKeyEngine *self = data;
    timer = 0;
    if (waiting_erase) {
        --waiting_erase;
        last_edit = g_get_monotonic_time();
        stroke(&self->parent, IBUS_KEY_BackSpace, 14);
        timer = g_timeout_add(PACE_MS, pace, self);
        return G_SOURCE_REMOVE;
    }
    if (waiting_count) {
        last_edit = g_get_monotonic_time();
        commit(&self->parent, waiting, waiting_count);
        waiting_count = 0;
        timer = g_timeout_add(PACE_MS, pace, self);
        return G_SOURCE_REMOVE;
    }
    while (!timer && !g_queue_is_empty(&held)) {
        Key *key = g_queue_pop_head(&held);
        if (!handle_key(self, key))
            ibus_engine_forward_key_event(&self->parent, key->keyval, key->keycode, key->state);
        g_free(key);
    }
    return G_SOURCE_REMOVE;
}

// The focus is leaving: write what is due now, and drop keys meant for later.
static void stop_pacing(TKeyEngine *self) {
    if (timer) g_source_remove(timer);
    timer = 0;
    while (waiting_erase) {
        stroke(&self->parent, IBUS_KEY_BackSpace, 14);
        --waiting_erase;
    }
    if (waiting_count) commit(&self->parent, waiting, waiting_count);
    waiting_count = 0;
    g_queue_foreach(&held, (GFunc)(void (*)(void))g_free, NULL);
    g_queue_clear(&held);
}

static void replace(TKeyEngine *self, int erase, const uint16_t *units, int count) {
    IBusEngine *engine = &self->parent;
    remember(erase, units, count);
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
        pace(self);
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
    if (count == TK_CONSUMED) return TRUE;
    if (count == 0) {
        out[0] = (uint16_t)code;
        remember(code == 8, out, code != 8);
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
    forget_word();
    // Asking once tells the client that surrounding text is wanted.
    ibus_engine_get_surrounding_text(engine, NULL, NULL, NULL);
}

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

// The caret may have moved without a reset. Then the word before it is not the
// one tKey wrote, and must not be edited as if it were.
static void surrounding(IBusEngine *engine, IBusText *text, guint cursor, guint anchor) {
    IBUS_ENGINE_CLASS(tkey_engine_parent_class)->set_surrounding_text(engine, text, cursor, anchor);
    if (!written || since_edit() < SETTLED_MS) return;
    glong length = 0;
    gunichar *left = g_utf8_to_ucs4_fast(ibus_text_get_text(text), -1, &length);
    guint caret = MIN(MIN(cursor, anchor), (guint)length);
    gboolean same = caret >= (guint)written;
    for (int i = 0; same && i < written; ++i) same = left[caret - written + i] == word[i];
    g_free(left);
    if (!same) forget_word();
}

static void tkey_engine_init(TKeyEngine *self) { (void)self; }

static void tkey_engine_class_init(TKeyEngineClass *klass) {
    IBusEngineClass *base = IBUS_ENGINE_CLASS(klass);
    base->process_key_event = process_key;
    base->set_capabilities = set_capabilities;
    base->set_content_type = set_content_type;
    base->focus_in = focus_in;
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
    ibus_factory_add_engine(factory, "tkey", tkey_engine_get_type());
    if (argc > 1 && !strcmp(argv[1], "--ibus"))
        ibus_bus_request_name(bus, "org.freedesktop.IBus.tKey", 0);
    ibus_main();
    return 0;
}
