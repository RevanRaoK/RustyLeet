#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    int64_t *a = NULL;
    if (n > 0) {
        a = malloc(n * sizeof(*a));
        if (a == NULL) {
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &a[i]) != 1) {
                free(a);
                return 1;
            }
        }
    }
    int64_t *diff = calloc(n + 1, sizeof(*diff));
    if (diff == NULL) {
        free(a);
        return 1;
    }
    if (n > 0) {
        diff[0] = a[0];
        for (size_t i = 1; i < n; ++i) {
            diff[i] = a[i] - a[i - 1];
        }
    }
    size_t q = 0;
    if (scanf("%zu", &q) != 1) {
        free(diff);
        free(a);
        return 1;
    }
    for (size_t k = 0; k < q; ++k) {
        size_t l = 0;
        size_t r = 0;
        int64_t delta = 0;
        if (scanf("%zu %zu %" SCNd64, &l, &r, &delta) != 3) {
            free(diff);
            free(a);
            return 1;
        }
        diff[l] += delta;
        diff[r] -= delta;
    }
    int64_t running = 0;
    for (size_t i = 0; i < n; ++i) {
        running += diff[i];
        a[i] = running;
    }
    for (size_t i = 0; i < n; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, a[i]);
    }
    putchar('\n');
    free(diff);
    free(a);
    return 0;
}
