#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int64_t first_index(const int64_t *a, size_t n, int64_t target) {
    size_t lo = 0;
    size_t hi = n;
    while (lo < hi) {
        size_t mid = lo + (hi - lo) / 2;
        if (a[mid] < target) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if (lo < n && a[lo] == target) {
        return (int64_t)lo;
    }
    return -1;
}

int main(void) {
    size_t n = 0;
    int64_t target = 0;
    if (scanf("%zu %" SCNd64, &n, &target) != 2) {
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
    int64_t result = first_index(a, n, target);
    printf("%" PRId64 "\n", result);
    free(a);
    return 0;
}
