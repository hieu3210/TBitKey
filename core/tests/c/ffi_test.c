#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "tbitkey.h"

/* Simulates an app's text field: apply each result to a buffer. */
static void type(TbkEngine *e, const char *keys, char *screen) {
    for (const char *k = keys; *k; k++) {
        TbkResult r;
        tbk_process_key(e, (uint32_t)(unsigned char)*k, &r);
        size_t len = strlen(screen);
        if (!r.handled) { screen[len] = *k; screen[len + 1] = 0; continue; }
        for (uint32_t i = 0; i < r.backspaces; i++) {          /* delete UTF-8 chars */
            len = strlen(screen);
            do { len--; } while (len > 0 && (screen[len] & 0xC0) == 0x80);
            screen[len] = 0;
        }
        strncat(screen, (const char *)r.text, r.text_len);
    }
}

int main(void) {
    TbkEngine *e = tbk_engine_new();
    char screen[256] = {0};
    type(e, "Vieetj Nam ", screen);
    assert(strcmp(screen, "Việt Nam ") == 0);

    tbk_set_input_method(e, TBK_VNI);
    screen[0] = 0;
    type(e, "d9u7o7c5", screen);
    assert(strcmp(screen, "được") == 0);

    char *s = tbk_type_text(e, "ngu7o7i2");
    assert(strcmp(s, "người") == 0);
    tbk_string_free(s);

    s = tbk_convert("Việt", TBK_CS_UNICODE, TBK_CS_VIQR);
    assert(strcmp(s, "Vie^.t") == 0);
    tbk_string_free(s);

    tbk_engine_free(e);
    printf("ffi ok (tbitkey %s)\n", tbk_version());
    return 0;
}
