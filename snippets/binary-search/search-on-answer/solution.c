#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static bool can_ship(const int64_t *weights, size_t n, int64_t days, int64_t capacity) {
    int64_t used_days = 1;
    int64_t load = 0;
    for (size_t i = 0; i < n; ++i) {
        if (load + weights[i] > capacity) {
            ++used_days;
            load = weights[i];
        } else {
            load += weights[i];
        }
    }
    return used_days <= days;
}

static int64_t min_capacity(const int64_t *weights, size_t n, int64_t days) {
    if (n == 0) {
        return 0;
    }
    int64_t max_weight = weights[0];
    int64_t total = 0;
    for (size_t i = 0; i < n; ++i) {
        if (weights[i] > max_weight) {
            max_weight = weights[i];
        }
        total += weights[i];
    }
    int64_t lo = max_weight;
    int64_t hi = total;
    while (lo < hi) {
        int64_t mid = lo + (hi - lo) / 2;
        if (can_ship(weights, n, days, mid)) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    return lo;
}

int main(void) {
    size_t n = 0;
    int64_t days = 0;
    if (scanf("%zu %" SCNd64, &n, &days) != 2) {
        return 1;
    }
    int64_t *weights = NULL;
    if (n > 0) {
        weights = malloc(n * sizeof(*weights));
        if (weights == NULL) {
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &weights[i]) != 1) {
                free(weights);
                return 1;
            }
        }
    }
    int64_t result = min_capacity(weights, n, days);
    printf("%" PRId64 "\n", result);
    free(weights);
    return 0;
}
