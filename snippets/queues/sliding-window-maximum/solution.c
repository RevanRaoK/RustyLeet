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
    if (count > 0) {
        values = malloc(count * sizeof(*values));
        if (values == NULL) {
            return 1;
        }
        for (size_t i = 0; i < count; ++i) {
            if (scanf("%" SCNd64, &values[i]) != 1) {
                free(values);
                return 1;
            }
        }
    }
    int64_t k = 0;
    if (scanf("%" SCNd64, &k) != 1) {
        free(values);
        return 1;
    }
    size_t *deque = NULL;
    int64_t *maxima = NULL;
    size_t maxima_count = 0;
    if (k > 0 && (size_t)k <= count) {
        size_t window = (size_t)k;
        deque = malloc(count * sizeof(*deque));
        maxima = malloc(count * sizeof(*maxima));
        if (deque == NULL || maxima == NULL) {
            free(values);
            free(deque);
            free(maxima);
            return 1;
        }
        size_t head = 0;
        size_t tail = 0;
        for (size_t i = 0; i < count; ++i) {
            while (tail > head && i - deque[head] >= window) {
                ++head;
            }
            while (tail > head && values[deque[tail - 1]] <= values[i]) {
                --tail;
            }
            deque[tail++] = i;
            if (i + 1 >= window) {
                maxima[maxima_count++] = values[deque[head]];
            }
        }
    }
    for (size_t i = 0; i < maxima_count; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, maxima[i]);
    }
    putchar('\n');
    free(values);
    free(deque);
    free(maxima);
    return 0;
}
