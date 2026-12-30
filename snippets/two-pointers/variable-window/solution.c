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
    int64_t limit = 0;
    if (scanf("%" SCNd64, &limit) != 1) {
        free(a);
        return 1;
    }
    size_t left = 0;
    int64_t total = 0;
    size_t best_len = 0;
    size_t best_left = 0;
    for (size_t right = 0; right < n; ++right) {
        total += a[right];
        while (total > limit && left <= right) {
            total -= a[left];
            ++left;
        }
        size_t length = (left <= right) ? right - left + 1 : 0;
        if (length > best_len) {
            best_len = length;
            best_left = left;
        }
    }
    printf("%zu %zu\n", best_len, best_left);
    free(a);
    return 0;
}
