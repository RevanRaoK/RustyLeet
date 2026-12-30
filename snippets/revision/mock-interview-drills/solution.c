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
    }
    if (n == 0) {
        putchar('\n');
        free(values);
        return 0;
    }
    size_t slow = 0;
    for (size_t fast = 1; fast < n; ++fast) {
        if (values[fast] != values[slow]) {
            ++slow;
            values[slow] = values[fast];
        }
    }
    for (size_t i = 0; i <= slow; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, values[i]);
    }
    putchar('\n');
    free(values);
    return 0;
}
