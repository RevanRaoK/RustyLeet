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
    int64_t target = 0;
    if (scanf("%" SCNd64, &target) != 1) {
        free(a);
        return 1;
    }
    size_t l = 0;
    size_t r = n;
    while (l + 1 < r) {
        size_t right = r - 1;
        int64_t sum = a[l] + a[right];
        if (sum == target) {
            printf("%zu %zu\n", l, right);
            free(a);
            return 0;
        }
        if (sum < target) {
            ++l;
        } else {
            --r;
        }
    }
    puts("-1");
    free(a);
    return 0;
}
