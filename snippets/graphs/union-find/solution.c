#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static size_t find_root(size_t *parent, size_t x) {
    size_t root = x;
    while (parent[root] != root) {
        root = parent[root];
    }
    while (parent[x] != x) {
        size_t next = parent[x];
        parent[x] = root;
        x = next;
    }
    return root;
}

static void unite(size_t *parent, size_t *size, size_t *components, size_t a, size_t b) {
    size_t ra = find_root(parent, a);
    size_t rb = find_root(parent, b);
    if (ra == rb) {
        return;
    }
    if (size[ra] < size[rb] || (size[ra] == size[rb] && ra > rb)) {
        size_t tmp = ra;
        ra = rb;
        rb = tmp;
    }
    parent[rb] = ra;
    size[ra] += size[rb];
    *components -= 1;
}

int main(void) {
    size_t n = 0;
    size_t m = 0;
    if (scanf("%zu %zu", &n, &m) != 2) {
        return 1;
    }
    size_t *parent = NULL;
    size_t *size = NULL;
    size_t components = 0;
    if (n > 0) {
        parent = malloc(n * sizeof(*parent));
        size = malloc(n * sizeof(*size));
        if (parent == NULL || size == NULL) {
            free(parent);
            free(size);
            return 1;
        }
        for (size_t i = 0; i < n; ++i) {
            parent[i] = i;
            size[i] = 1;
        }
        components = n;
    }
    for (size_t e = 0; e < m; ++e) {
        size_t u = 0;
        size_t v = 0;
        if (scanf("%zu %zu", &u, &v) != 2) {
            free(parent);
            free(size);
            return 1;
        }
        unite(parent, size, &components, u, v);
    }
    printf("components: %zu\n", components);
    fputs("roots:", stdout);
    for (size_t i = 0; i < n; ++i) {
        printf(" %zu", find_root(parent, i));
    }
    putchar('\n');
    free(parent);
    free(size);
    return 0;
}
