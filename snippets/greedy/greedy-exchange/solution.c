#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int64_t duration;
    size_t index;
} Job;

static int cmp_job(const void *left, const void *right) {
    const Job *a = (const Job *)left;
    const Job *b = (const Job *)right;
    if (a->duration < b->duration) {
        return -1;
    }
    if (a->duration > b->duration) {
        return 1;
    }
    if (a->index < b->index) {
        return -1;
    }
    if (a->index > b->index) {
        return 1;
    }
    return 0;
}

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    Job *jobs = NULL;
    if (n > 0) {
        jobs = malloc(n * sizeof(*jobs));
        if (jobs == NULL) {
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &jobs[i].duration) != 1) {
                free(jobs);
                return 1;
            }
            jobs[i].index = i;
        }
        qsort(jobs, n, sizeof(*jobs), cmp_job);
    }
    int64_t total = 0;
    int64_t elapsed = 0;
    for (size_t i = 0; i < n; ++i) {
        elapsed += jobs[i].duration;
        total += elapsed;
    }
    printf("%" PRId64 "\n", total);
    for (size_t i = 0; i < n; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%zu", jobs[i].index + 1);
    }
    putchar('\n');
    free(jobs);
    return 0;
}
