#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1) {
        return 1;
    }
    int64_t *values = NULL;
    if (n > 0) {
        values = malloc((size_t)n * sizeof(*values));
        if (values == NULL) {
            return 1;
        }
        for (int64_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &values[i]) != 1) {
                free(values);
                return 1;
            }
        }
    }
    int64_t target = 0;
    if (scanf("%" SCNd64, &target) != 1) {
        free(values);
        return 1;
    }
    int64_t lo = 0;
    int64_t hi = n - 1;
    int64_t answer = n;
    while (lo <= hi) {
        int64_t mid = lo + (hi - lo) / 2;
        if (values[mid] < target) {
            lo = mid + 1;
        } else {
            answer = mid;
            hi = mid - 1;
        }
    }
    printf("%" PRId64 "\n", answer);
    free(values);
    return 0;
}
