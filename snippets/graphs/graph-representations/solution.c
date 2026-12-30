#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int cmp_int(const void *left, const void *right) {
    const int a = *(const int *)left;
    const int b = *(const int *)right;
    if (a < b) {
        return -1;
    }
    if (a > b) {
        return 1;
    }
    return 0;
}

int main(void) {
    size_t n = 0;
    size_t m = 0;
    if (scanf("%zu %zu", &n, &m) != 2) {
        return 1;
    }
    int *from = NULL;
    int *to = NULL;
    size_t *deg = NULL;
    size_t *fill = NULL;
    int **adj = NULL;
    if (m > 0) {
        from = malloc(m * sizeof(*from));
        to = malloc(m * sizeof(*to));
        if (from == NULL || to == NULL) {
            free(from);
            free(to);
            return 1;
        }
    }
    if (n > 0) {
        deg = calloc(n, sizeof(*deg));
        fill = calloc(n, sizeof(*fill));
        adj = calloc(n, sizeof(*adj));
        if (deg == NULL || fill == NULL || adj == NULL) {
            free(deg);
            free(fill);
            free(adj);
            free(from);
            free(to);
            return 1;
        }
    }
    for (size_t e = 0; e < m; ++e) {
        int u = 0;
        int v = 0;
        if (scanf("%d %d", &u, &v) != 2) {
            free(deg);
            free(fill);
            free(adj);
            free(from);
            free(to);
            return 1;
        }
        from[e] = u;
        to[e] = v;
        deg[(size_t)u]++;
        deg[(size_t)v]++;
    }
    for (size_t i = 0; i < n; ++i) {
        if (deg[i] > 0) {
            adj[i] = malloc(deg[i] * sizeof(*adj[i]));
            if (adj[i] == NULL) {
                for (size_t j = 0; j < i; ++j) {
                    free(adj[j]);
                }
                free(adj);
                free(deg);
                free(fill);
                free(from);
                free(to);
                return 1;
            }
        }
    }
    for (size_t e = 0; e < m; ++e) {
        int u = from[e];
        int v = to[e];
        adj[(size_t)u][fill[(size_t)u]++] = v;
        adj[(size_t)v][fill[(size_t)v]++] = u;
    }
    for (size_t i = 0; i < n; ++i) {
        if (deg[i] > 0) {
            qsort(adj[i], deg[i], sizeof(*adj[i]), cmp_int);
        }
    }
    for (size_t i = 0; i < n; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%zu", deg[i]);
    }
    putchar('\n');
    for (size_t i = 0; i < n; ++i) {
        printf("%zu:", i);
        for (size_t k = 0; k < deg[i]; ++k) {
            printf(" %d", adj[i][k]);
        }
        putchar('\n');
    }
    for (size_t i = 0; i < n; ++i) {
        free(adj[i]);
    }
    free(adj);
    free(deg);
    free(fill);
    free(from);
    free(to);
    return 0;
}
