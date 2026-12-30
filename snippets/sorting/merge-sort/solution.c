#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static void merge(int64_t *a, int64_t *tmp, size_t l, size_t m, size_t r) {
    size_t i = l;
    size_t j = m;
    size_t k = l;
    while (i < m && j < r) {
        if (a[i] <= a[j]) {
            tmp[k] = a[i];
            ++i;
        } else {
            tmp[k] = a[j];
            ++j;
        }
        ++k;
    }
    while (i < m) {
        tmp[k] = a[i];
        ++i;
        ++k;
    }
    while (j < r) {
        tmp[k] = a[j];
        ++j;
        ++k;
    }
    for (size_t t = l; t < r; ++t) {
        a[t] = tmp[t];
    }
}

static void merge_sort(int64_t *a, int64_t *tmp, size_t l, size_t r) {
    if (r - l <= 1) {
        return;
    }
    size_t m = l + (r - l) / 2;
    merge_sort(a, tmp, l, m);
    merge_sort(a, tmp, m, r);
    merge(a, tmp, l, m, r);
}

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    int64_t *a = NULL;
    int64_t *tmp = NULL;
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
        tmp = malloc(n * sizeof(*tmp));
        if (tmp == NULL) {
            free(a);
            return 1;
        }
        merge_sort(a, tmp, 0, n);
    }
    for (size_t i = 0; i < n; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, a[i]);
    }
    putchar('\n');
    free(tmp);
    free(a);
    return 0;
}
