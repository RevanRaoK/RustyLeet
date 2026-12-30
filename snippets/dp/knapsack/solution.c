#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t n = 0;
    int64_t capacity = 0;
    if (scanf("%zu %" SCNd64, &n, &capacity) != 2) {
        return 1;
    }
    if (capacity < 0) {
        return 1;
    }
    size_t size = (size_t)capacity + 1;
    int64_t *dp = calloc(size, sizeof(*dp));
    if (dp == NULL) {
        return 1;
    }
    for (size_t i = 0; i < n; ++i) {
        int64_t weight = 0;
        int64_t value = 0;
        if (scanf("%" SCNd64 " %" SCNd64, &weight, &value) != 2) {
            free(dp);
            return 1;
        }
        if (weight < 0 || weight > capacity) {
            continue;
        }
        for (int64_t c = capacity; c >= weight; --c) {
            int64_t candidate = dp[(size_t)(c - weight)] + value;
            if (candidate > dp[(size_t)c]) {
                dp[(size_t)c] = candidate;
            }
        }
    }
    printf("%" PRId64 "\n", dp[(size_t)capacity]);
    free(dp);
    return 0;
}
