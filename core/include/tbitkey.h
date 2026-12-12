/*
 * TBitKey core — C API.
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Usage per keystroke:
 *   TbkResult r;
 *   tbk_process_key(engine, codepoint, &r);
 *   if (r.handled) { send r.backspaces x Backspace; type r.text (UTF-8, r.text_len bytes); swallow key }
 *   else           { let the key through }
 *
 * Call tbk_reset() on mouse clicks, arrow/navigation keys, focus changes and
 * shortcuts (Cmd/Ctrl/Alt + key). One engine per thread at a time.
 */
#ifndef TBITKEY_H
#define TBITKEY_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct TbkEngine TbkEngine;

#define TBK_TEXT_CAP 256

typedef struct TbkResult {
    uint32_t handled;     /* 0 = pass the key through, 1 = replace */
    uint32_t backspaces;  /* characters to delete before typing text */
    uint32_t text_len;    /* bytes of UTF-8 in text */
    uint8_t  text[TBK_TEXT_CAP];
} TbkResult;

/* Input methods */
enum { TBK_TELEX = 0, TBK_SIMPLE_TELEX = 1, TBK_VNI = 2, TBK_VIQR = 3 };

/* Charsets */
enum {
    TBK_CS_UNICODE = 0,
    TBK_CS_UNICODE_COMPOSITE = 1,
    TBK_CS_TCVN3 = 2,
    TBK_CS_VNI_WINDOWS = 3,
    TBK_CS_VIQR = 4,
    TBK_CS_VISCII = 5,
    TBK_CS_CP1258 = 6
};

/* Options for tbk_set_option */
enum {
    TBK_OPT_MODERN_TONE = 1,    /* hoà/thuỷ instead of hòa/thủy */
    TBK_OPT_SPELL_CHECK = 2,    /* keep non-Vietnamese (English) words as typed */
    TBK_OPT_TELEX_BRACKETS = 3, /* Telex [ -> ơ, ] -> ư */
    TBK_OPT_MACRO = 4,          /* text expansion (gõ tắt) */
    TBK_OPT_EMOJI = 5,          /* emoji codes: ":)" + Space -> 🙂 */
    TBK_OPT_W_TO_U = 6          /* Telex: lone w -> ư (off: W stays W) */
};

TbkEngine *tbk_engine_new(void);
void tbk_engine_free(TbkEngine *e);

void tbk_set_input_method(TbkEngine *e, uint32_t method);
void tbk_set_charset(TbkEngine *e, uint32_t charset);
void tbk_set_option(TbkEngine *e, uint32_t option, bool on);
void tbk_set_enabled(TbkEngine *e, bool on);
bool tbk_is_enabled(const TbkEngine *e);
void tbk_reset(TbkEngine *e);

void tbk_process_key(TbkEngine *e, uint32_t codepoint, TbkResult *out);
void tbk_process_backspace(TbkEngine *e, TbkResult *out);

void tbk_macro_set(TbkEngine *e, const char *key, const char *value);
void tbk_macro_clear(TbkEngine *e);
uint32_t tbk_macro_load_text(TbkEngine *e, const char *text);

void tbk_emoji_set(TbkEngine *e, const char *code, const char *emoji);
void tbk_emoji_clear(TbkEngine *e);
/* Built-in emoji codes, "code<TAB>emoji" lines; static, do not free. */
const char *tbk_emoji_defaults(void);

/* Returned strings must be freed with tbk_string_free. */
char *tbk_convert(const char *text, uint32_t from, uint32_t to);
char *tbk_type_text(const TbkEngine *e, const char *keys);
void tbk_string_free(char *s);

const char *tbk_version(void);

#ifdef __cplusplus
}
#endif

#endif /* TBITKEY_H */
