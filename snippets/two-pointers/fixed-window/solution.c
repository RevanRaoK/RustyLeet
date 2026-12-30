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
    int64_t k = 0;
    if (scanf("%" SCNd64, &k) != 1) {
        free(a);
        return 1;
    }
    if (k <= 0 || (uint64_t)k > (uint64_t)n) {
        puts("none");
        free(a);
        return 0;
    }
    size_t width = (size_t)k;
    int64_t current = 0;
    for (size_t i = 0; i < width; ++i) {
        current += a[i];
    }
    int64_t best = current;
    for (size_t right = width; right < n; ++right) {
        current += a[right] - a[right - width];
        if (current > best) {
            best = current;
        }
    }
    printf("%" PRId64 "\n", best);
    free(a);
    return 0;
}
