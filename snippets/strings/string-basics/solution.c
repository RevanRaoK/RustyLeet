#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    char *s = NULL;
    if (n > 0) {
        s = malloc(n + 1);
        if (s == NULL) {
            return 1;
        }
        if (scanf("%s", s) != 1) {
            free(s);
            return 1;
        }
    }
    char *encoded = malloc(2 * n + 2);
    if (encoded == NULL) {
        free(s);
        return 1;
    }
    size_t out = 0;
    size_t i = 0;
    while (i < n) {
        size_t j = i + 1;
        while (j < n && s[j] == s[i]) {
            ++j;
        }
        encoded[out++] = s[i];
        char count[32];
        int written = snprintf(count, sizeof(count), "%zu", j - i);
        if (written < 0) {
            free(encoded);
            free(s);
            return 1;
        }
        memcpy(encoded + out, count, (size_t)written);
        out += (size_t)written;
        i = j;
    }
    encoded[out] = '\0';
    puts(encoded);
    free(encoded);
    free(s);
    return 0;
}
