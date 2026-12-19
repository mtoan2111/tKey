// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
enum { TK9_CAP = 16, TK9_LEFT = TK9_CAP - 2 };
typedef struct TKSource TKSource;
TKSource *tk_source_start(bool vni, uint32_t thread);
bool tk_source_allowed(const TKSource *);
void tk_source_stop(TKSource *);
typedef struct TK9Session TK9Session;
typedef struct { uint32_t erase, count; uint16_t text[TK9_CAP]; } TK9Change;
TK9Session *tk9_new(bool vni);
void tk9_free(TK9Session *);
void tk9_reset(TK9Session *);
// true requests one replacement. False passes the physical event unchanged.
// Only call for a confirmed ordinary editor with an empty selection. Supply
// 0 at a confirmed end of document or 0xffff when lookahead is unavailable.
bool tk9_plan(TK9Session *, uint32_t key, const uint16_t *left, size_t len,
              uint16_t right, TK9Change *);
#ifdef __cplusplus
}
#endif
