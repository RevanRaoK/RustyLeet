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

static void heap_push(int *heap, size_t *size, int value) {
    size_t i = (*size)++;
    heap[i] = value;
    while (i > 0) {
        size_t parent = (i - 1) / 2;
        if (heap[parent] <= heap[i]) {
            break;
        }
        int tmp = heap[parent];
        heap[parent] = heap[i];
        heap[i] = tmp;
        i = parent;
    }
}

static int heap_pop(int *heap, size_t *size) {
    int top = heap[0];
    --(*size);
    if (*size > 0) {
        heap[0] = heap[*size];
        size_t i = 0;
        for (;;) {
            size_t left = 2 * i + 1;
            size_t right = 2 * i + 2;
            size_t smallest = i;
            if (left < *size && heap[left] < heap[smallest]) {
                smallest = left;
            }
            if (right < *size && heap[right] < heap[smallest]) {
                smallest = right;
            }
            if (smallest == i) {
                break;
            }
            int tmp = heap[i];
            heap[i] = heap[smallest];
            heap[smallest] = tmp;
            i = smallest;
        }
    }
    return top;
}

int main(void) {
    size_t n = 0;
    size_t m = 0;
    if (scanf("%zu %zu", &n, &m) != 2) {
        return 1;
    }
    int *from = NULL;
    int *to = NULL;
    size_t *outdeg = NULL;
    size_t *fill = NULL;
    size_t *indegree = NULL;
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
        outdeg = calloc(n, sizeof(*outdeg));
        fill = calloc(n, sizeof(*fill));
        indegree = calloc(n, sizeof(*indegree));
        adj = calloc(n, sizeof(*adj));
        if (outdeg == NULL || fill == NULL || indegree == NULL || adj == NULL) {
            free(outdeg);
            free(fill);
            free(indegree);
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
            free(outdeg);
            free(fill);
            free(indegree);
            free(adj);
            free(from);
            free(to);
            return 1;
        }
        from[e] = u;
        to[e] = v;
        outdeg[(size_t)u]++;
        indegree[(size_t)v]++;
    }
    for (size_t i = 0; i < n; ++i) {
        if (outdeg[i] > 0) {
            adj[i] = malloc(outdeg[i] * sizeof(*adj[i]));
            if (adj[i] == NULL) {
                for (size_t j = 0; j < i; ++j) {
                    free(adj[j]);
                }
                free(adj);
                free(outdeg);
                free(fill);
                free(indegree);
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
    }
    for (size_t i = 0; i < n; ++i) {
        if (outdeg[i] > 0) {
            qsort(adj[i], outdeg[i], sizeof(*adj[i]), cmp_int);
        }
    }
    int *heap = NULL;
    int *order = NULL;
    if (n > 0) {
        heap = malloc(n * sizeof(*heap));
        order = malloc(n * sizeof(*order));
        if (heap == NULL || order == NULL) {
            free(heap);
            free(order);
            for (size_t i = 0; i < n; ++i) {
                free(adj[i]);
            }
            free(adj);
            free(outdeg);
            free(fill);
            free(indegree);
            free(from);
            free(to);
            return 1;
        }
    }
    size_t heap_size = 0;
    for (size_t i = 0; i < n; ++i) {
        if (indegree[i] == 0) {
            heap_push(heap, &heap_size, (int)i);
        }
    }
    size_t count = 0;
    while (heap_size > 0) {
        int u = heap_pop(heap, &heap_size);
        order[count++] = u;
        for (size_t k = 0; k < outdeg[(size_t)u]; ++k) {
            int v = adj[(size_t)u][k];
            indegree[(size_t)v]--;
            if (indegree[(size_t)v] == 0) {
                heap_push(heap, &heap_size, v);
            }
        }
    }
    if (count != n) {
        fputs("cycle\n", stdout);
    } else {
        for (size_t i = 0; i < count; ++i) {
            if (i > 0) {
                putchar(' ');
            }
            printf("%d", order[i]);
        }
        putchar('\n');
    }
    free(heap);
    free(order);
    for (size_t i = 0; i < n; ++i) {
        free(adj[i]);
    }
    free(adj);
    free(outdeg);
    free(fill);
    free(indegree);
    free(from);
    free(to);
    return 0;
}
