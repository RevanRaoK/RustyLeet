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
    size_t write = 0;
    for (size_t i = 0; i < n; ++i) {
        if (a[i] != target) {
            a[write] = a[i];
            ++write;
        }
    }
    printf("%zu\n", write);
    for (size_t i = 0; i < write; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, a[i]);
    }
    putchar('\n');
    free(a);
    return 0;
}
