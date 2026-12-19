// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif
// Synchronous. Call on a worker thread. The receiver must copy the bytes.
int tk_update_check(char version[32]);
int tk_update_download(const char *version, void *context,
    void (*receive)(void *, const uint8_t *, size_t));
// Single input thread. tk_key returns zero to pass the original event through,
// TK_CONSUMED for suppression, TK_DELETE for erase only, or the replacement length.
enum { TK_CONSUMED = -1, TK_DELETE = -2, TK_RESTORE = 0x110000, TK_BYPASS = 0x110001, TK_RELAX = 0x110002,
       TK_MACRO_ENTER = 0x110003, TK_MACRO_SHIFT = 0x110004 };
#ifdef __APPLE__
void tk_game_reset(void);
// Bit 0 composes this key, bit 1 resets composition, bit 2 indicates chat,
// bit 3 suppresses chat-origin or manual delimiter repeats.
uint8_t tk_game_event(uint8_t mode, uint8_t key, uint8_t action, bool up, bool repeated, bool editable);
void tk_route_configure(size_t method, bool compatible, bool ready);
bool tk_local_owns_input(void);
bool tk_hook_owns_input(void);
#endif
void tk_configure(bool vni, bool modern, bool literal_address);
void tk_options(bool free_marking, bool expand);
void tk_language_mode(bool english, bool expand);
bool tk_add(const char *key, const char *value);
const char *tk_dictionary(void);
bool tk_disable_rule(const char *key);
bool tk_rule(const char *key,const char *value,bool install);
// flags: 1 restore, 2 relaxed, 4 English, 8 case-sensitive, 16 punctuation, 32 capitalize, 64 autocorrect
// Bits 7-8 select the expansion key: 0 Space, 1 Enter, 2 standalone Shift.
bool tk_features(size_t method, size_t encoding, uint32_t flags, const char *map);
// Backspace removes one code point (true, Chromium) or a letter with its
// combining marks (false, Cocoa). Matters only for the combining Unicode encoding.
void tk_code_point_erase(bool on);
void tk_suppress_expansion(void);
bool tk_validate(const char *key,const char *value);
const uint8_t *tk_sound(bool vi,size_t *len);
size_t tk_convert(const uint8_t *data,size_t len,size_t from,size_t to,bool file,uint8_t *out,size_t cap);
void tk_reset(void);
enum { TK_CARET_BUFFER = 16 };
bool tk_caret_tone(uint32_t code);
// Pass min(caret, 14) units to the left and one on the right (0 at EOF).
// The result is both the number of units to erase and the output length.
int tk_reaccent(uint32_t code, const uint16_t *left, size_t len, uint16_t right,
                uint16_t out[TK_CARET_BUFFER]);
// Report modifier state after the event. Other keys cancel the gesture.
bool tk_ctrl_shift(bool ctrl, bool shift, bool other);
// True: word ended, pass the physical Space through. False: check the
// current target before calling tk_key(32, ...) for a possible abbreviation.
bool tk_plain_space(void);
size_t tk_preview(const char *sample, uint16_t *out, size_t capacity);
int tk_key(uint32_t character, bool address, bool secure, int *erase, uint16_t *out);
enum { TK_CAPACITY = 256 };
bool tk_address_label(const char *utf8);
// Caller provides TK_CAPACITY units for tk_key and 2 * TK_CAPACITY + 2 here.
int tk_sequence(bool address, int erase, const uint16_t *text, int count, uint16_t *events);
#ifdef __cplusplus
}
#endif
