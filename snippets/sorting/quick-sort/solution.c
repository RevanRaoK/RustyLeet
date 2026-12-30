#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static void swap_int64(int64_t *x, int64_t *y) {
    int64_t temp = *x;
    *x = *y;
    *y = temp;
}

static void quick_sort(int64_t *a, int lo, int hi) {
    if (lo >= hi) {
        return;
    }
    int mid = lo + (hi - lo) / 2;
    int64_t x = a[lo];
    int64_t y = a[mid];
    int64_t z = a[hi];
    if (x > y) {
        swap_int64(&x, &y);
    }
    if (y > z) {
        swap_int64(&y, &z);
    }
    if (x > y) {
        swap_int64(&x, &y);
    }
    int64_t pivot = y;
    int lt = lo;
    int i = lo;
    int gt = hi;
    while (i <= gt) {
        if (a[i] < pivot) {
            swap_int64(&a[lt], &a[i]);
            ++lt;
            ++i;
        } else if (a[i] > pivot) {
            swap_int64(&a[gt], &a[i]);
            --gt;
        } else {
            ++i;
        }
    }
    if (lo < lt) {
        quick_sort(a, lo, lt - 1);
    }
    if (gt < hi) {
        quick_sort(a, gt + 1, hi);
    }
}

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
    if (n > 1) {
        quick_sort(a, 0, (int)n - 1);
    }
    for (size_t i = 0; i < n; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, a[i]);
    }
    putchar('\n');
    free(a);
    return 0;
}
