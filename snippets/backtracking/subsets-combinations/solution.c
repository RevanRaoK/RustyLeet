#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int compare_i64(const void *lhs, const void *rhs) {
    int64_t a = *(const int64_t *)lhs;
    int64_t b = *(const int64_t *)rhs;
    if (a < b) {
        return -1;
    }
    if (a > b) {
        return 1;
    }
    return 0;
}

static void emit_subset(const int64_t *current, size_t len) {
    for (size_t i = 0; i < len; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, current[i]);
    }
    putchar('\n');
}

static void enumerate(const int64_t *values, size_t count, size_t start,
                      int64_t *current, size_t len) {
    emit_subset(current, len);
    for (size_t i = start; i < count; ++i) {
        current[len] = values[i];
        enumerate(values, count, i + 1, current, len + 1);
    }
}

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    int64_t *values = NULL;
    if (n > 0) {
        values = malloc(n * sizeof(*values));
        if (values == NULL) {
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &values[i]) != 1) {
                free(values);
                return 1;
            }
        }
        qsort(values, n, sizeof(*values), compare_i64);
    }
    size_t count = 0;
    for (size_t i = 0; i < n; ++i) {
        if (count == 0 || values[i] != values[count - 1]) {
            values[count] = values[i];
            ++count;
        }
    }
    int64_t *current = NULL;
    if (count > 0) {
        current = malloc(count * sizeof(*current));
        if (current == NULL) {
            free(values);
            return 1;
        }
    }
    enumerate(values, count, 0, current, 0);
    free(current);
    free(values);
    return 0;
}
