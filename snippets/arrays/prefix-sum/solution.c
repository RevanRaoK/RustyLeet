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
    int64_t *prefix = NULL;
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
    prefix = malloc((n + 1) * sizeof(*prefix));
    if (prefix == NULL) {
        free(a);
        return 1;
    }
    prefix[0] = 0;
    for (size_t i = 0; i < n; ++i) {
        prefix[i + 1] = prefix[i] + a[i];
    }
    size_t q = 0;
    if (scanf("%zu", &q) != 1) {
        free(prefix);
        free(a);
        return 1;
    }
    for (size_t k = 0; k < q; ++k) {
        size_t l = 0;
        size_t r = 0;
        if (scanf("%zu %zu", &l, &r) != 2) {
            free(prefix);
            free(a);
            return 1;
        }
        printf("%" PRId64 "\n", prefix[r] - prefix[l]);
    }
    free(prefix);
    free(a);
    return 0;
}
