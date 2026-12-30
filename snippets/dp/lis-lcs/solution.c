#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t n = 0;
    size_t m = 0;
    if (scanf("%zu %zu", &n, &m) != 2) {
        return 1;
    }
    int64_t *a = NULL;
    int64_t *b = NULL;
    int32_t *prev = malloc((m + 1) * sizeof(*prev));
    int32_t *cur = malloc((m + 1) * sizeof(*cur));
    if (prev == NULL || cur == NULL) {
        free(prev);
        free(cur);
        return 1;
    }
    if (n > 0) {
        a = malloc(n * sizeof(*a));
        if (a == NULL) {
            free(prev);
            free(cur);
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &a[i]) != 1) {
                free(a);
                free(prev);
                free(cur);
                return 1;
            }
        }
    }
    if (m > 0) {
        b = malloc(m * sizeof(*b));
        if (b == NULL) {
            free(a);
            free(prev);
            free(cur);
            return 1;
        }
        for (size_t j = 0; j < m; ++j) {
            if (scanf("%" SCNd64, &b[j]) != 1) {
                free(a);
                free(b);
                free(prev);
                free(cur);
                return 1;
            }
        }
    }
    for (size_t j = 0; j <= m; ++j) {
        prev[j] = 0;
        cur[j] = 0;
    }
    for (size_t i = 1; i <= n; ++i) {
        cur[0] = 0;
        for (size_t j = 1; j <= m; ++j) {
            if (a[i - 1] == b[j - 1]) {
                cur[j] = prev[j - 1] + 1;
            } else {
                cur[j] = prev[j] > cur[j - 1] ? prev[j] : cur[j - 1];
            }
        }
        int32_t *tmp = prev;
        prev = cur;
        cur = tmp;
    }
    printf("%" PRId32 "\n", prev[m]);
    free(a);
    free(b);
    free(prev);
    free(cur);
    return 0;
}
