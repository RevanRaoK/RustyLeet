#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int64_t rotated_search(const int64_t *a, size_t n, int64_t target) {
    int64_t lo = 0;
    int64_t hi = (int64_t)n - 1;
    while (lo <= hi) {
        int64_t mid = lo + (hi - lo) / 2;
        int64_t value = a[mid];
        if (value == target) {
            return mid;
        }
        int64_t left = a[lo];
        int64_t right = a[hi];
        if (left == value && value == right) {
            ++lo;
            --hi;
        } else if (left <= value) {
            if (left <= target && target < value) {
                hi = mid - 1;
            } else {
                lo = mid + 1;
            }
        } else {
            if (value < target && target <= right) {
                lo = mid + 1;
            } else {
                hi = mid - 1;
            }
        }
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
    int64_t result = rotated_search(a, n, target);
    printf("%" PRId64 "\n", result);
    free(a);
    return 0;
}
