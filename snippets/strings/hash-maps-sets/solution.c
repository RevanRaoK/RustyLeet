#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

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
    int counts[26] = {0};
    for (size_t i = 0; i < n; ++i) {
        ++counts[(unsigned char)(s[i] - 'a')];
    }
    for (size_t i = 0; i < n; ++i) {
        if (counts[(unsigned char)(s[i] - 'a')] == 1) {
            printf("%c\n", s[i]);
            free(s);
            return 0;
        }
    }
    puts("-1");
    free(s);
    return 0;
}
