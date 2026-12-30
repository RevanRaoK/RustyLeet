#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int64_t start;
    int64_t end;
    size_t index;
} Interval;

static int cmp_interval(const void *left, const void *right) {
    const Interval *a = (const Interval *)left;
    const Interval *b = (const Interval *)right;
    if (a->start != b->start) {
        return a->start < b->start ? -1 : 1;
    }
    if (a->end != b->end) {
        return a->end < b->end ? -1 : 1;
    }
    if (a->index != b->index) {
        return a->index < b->index ? -1 : 1;
    }
    return 0;
}

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    Interval *intervals = NULL;
    Interval *merged = NULL;
    if (n > 0) {
        intervals = malloc(n * sizeof(*intervals));
        merged = malloc(n * sizeof(*merged));
        if (intervals == NULL || merged == NULL) {
            free(intervals);
            free(merged);
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64 " %" SCNd64, &intervals[i].start, &intervals[i].end) != 2) {
                free(intervals);
                free(merged);
                return 1;
            }
            intervals[i].index = i;
        }
        qsort(intervals, n, sizeof(*intervals), cmp_interval);
    }
    size_t count = 0;
    for (size_t i = 0; i < n; ++i) {
        if (count > 0 && intervals[i].start <= merged[count - 1].end) {
            if (intervals[i].end > merged[count - 1].end) {
                merged[count - 1].end = intervals[i].end;
            }
        } else {
            merged[count++] = intervals[i];
        }
    }
    printf("%zu\n", count);
    for (size_t i = 0; i < count; ++i) {
        printf("%" PRId64 " %" PRId64 "\n", merged[i].start, merged[i].end);
    }
    free(merged);
    free(intervals);
    return 0;
}
