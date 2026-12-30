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
    int source = 0;
    if (scanf("%zu %zu %d", &n, &m, &source) != 3) {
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
    int *bfs_order = NULL;
    int *queue = NULL;
    int *dfs_order = NULL;
    int *stack = NULL;
    size_t *next_idx = NULL;
    int64_t *dist = NULL;
    unsigned char *bfs_seen = NULL;
    unsigned char *dfs_seen = NULL;
    if (n > 0) {
        bfs_order = malloc(n * sizeof(*bfs_order));
        queue = malloc(n * sizeof(*queue));
        dfs_order = malloc(n * sizeof(*dfs_order));
        stack = malloc(n * sizeof(*stack));
        next_idx = calloc(n, sizeof(*next_idx));
        dist = malloc(n * sizeof(*dist));
        bfs_seen = calloc(n, sizeof(*bfs_seen));
        dfs_seen = calloc(n, sizeof(*dfs_seen));
        if (bfs_order == NULL || queue == NULL || dfs_order == NULL || stack == NULL ||
            next_idx == NULL || dist == NULL || bfs_seen == NULL || dfs_seen == NULL) {
            goto error;
        }
    }
    for (size_t i = 0; i < n; ++i) {
        dist[i] = -1;
    }
    size_t bfs_count = 0;
    size_t q_head = 0;
    size_t q_tail = 0;
    queue[q_tail++] = source;
    bfs_seen[(size_t)source] = 1;
    dist[(size_t)source] = 0;
    while (q_head < q_tail) {
        int u = queue[q_head++];
        bfs_order[bfs_count++] = u;
        for (size_t k = 0; k < deg[(size_t)u]; ++k) {
            int v = adj[(size_t)u][k];
            if (!bfs_seen[(size_t)v]) {
                bfs_seen[(size_t)v] = 1;
                dist[(size_t)v] = dist[(size_t)u] + 1;
                queue[q_tail++] = v;
            }
        }
    }
    size_t dfs_count = 0;
    size_t stack_size = 0;
    stack[stack_size++] = source;
    dfs_seen[(size_t)source] = 1;
    dfs_order[dfs_count++] = source;
    while (stack_size > 0) {
        int u = stack[stack_size - 1];
        size_t *idx = &next_idx[(size_t)u];
        while (*idx < deg[(size_t)u] && dfs_seen[(size_t)adj[(size_t)u][*idx]]) {
            ++(*idx);
        }
        if (*idx < deg[(size_t)u]) {
            int v = adj[(size_t)u][*idx];
            ++(*idx);
            dfs_seen[(size_t)v] = 1;
            stack[stack_size++] = v;
            dfs_order[dfs_count++] = v;
        } else {
            --stack_size;
        }
    }
    fputs("bfs:", stdout);
    for (size_t i = 0; i < bfs_count; ++i) {
        printf(" %d", bfs_order[i]);
    }
    putchar('\n');
    fputs("dfs:", stdout);
    for (size_t i = 0; i < dfs_count; ++i) {
        printf(" %d", dfs_order[i]);
    }
    putchar('\n');
    fputs("dist:", stdout);
    for (size_t i = 0; i < n; ++i) {
        printf(" %" PRId64, dist[i]);
    }
    putchar('\n');
    free(bfs_order);
    free(queue);
    free(dfs_order);
    free(stack);
    free(next_idx);
    free(dist);
    free(bfs_seen);
    free(dfs_seen);
    for (size_t i = 0; i < n; ++i) {
        free(adj[i]);
    }
    free(adj);
    free(deg);
    free(fill);
    free(from);
    free(to);
    return 0;

error:
    free(bfs_order);
    free(queue);
    free(dfs_order);
    free(stack);
    free(next_idx);
    free(dist);
    free(bfs_seen);
    free(dfs_seen);
    for (size_t i = 0; i < n; ++i) {
        free(adj[i]);
    }
    free(adj);
    free(deg);
    free(fill);
    free(from);
    free(to);
    return 1;
}
