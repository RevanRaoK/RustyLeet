#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1 || n < 0) {
        return 1;
    }
    size_t count = (size_t)n;
    int64_t *values = NULL;
    int64_t *result = NULL;
    size_t *stack = NULL;
    if (count > 0) {
        values = malloc(count * sizeof(*values));
        result = malloc(count * sizeof(*result));
        stack = malloc(count * sizeof(*stack));
        if (values == NULL || result == NULL || stack == NULL) {
            free(values);
            free(result);
            free(stack);
            return 1;
        }
        for (size_t i = 0; i < count; ++i) {
            if (scanf("%" SCNd64, &values[i]) != 1) {
                free(values);
                free(result);
                free(stack);
                return 1;
            }
            result[i] = -1;
        }
    }
    size_t top = 0;
    for (size_t i = 0; i < count; ++i) {
        while (top > 0 && values[stack[top - 1]] < values[i]) {
            result[stack[top - 1]] = values[i];
            --top;
        }
        stack[top++] = i;
    }
    for (size_t i = 0; i < count; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, result[i]);
    }
    putchar('\n');
    free(values);
    free(result);
    free(stack);
    return 0;
}
