#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int u;
    int v;
    int64_t weight;
    int index;
} Edge;

typedef struct {
    int to;
    int64_t weight;
} AdjEdge;

typedef struct {
    size_t n;
    int *parent;
    size_t *size;
} DSU;

static int cmp_adj_edge(const void *left, const void *right) {
    const AdjEdge *a = (const AdjEdge *)left;
    const AdjEdge *b = (const AdjEdge *)right;
    if (a->to != b->to) {
        return a->to < b->to ? -1 : 1;
    }
    if (a->weight != b->weight) {
        return a->weight < b->weight ? -1 : 1;
    }
    return 0;
}

static size_t dsu_find(DSU *dsu, size_t x) {
    size_t root = x;
    while ((size_t)dsu->parent[root] != root) {
        root = (size_t)dsu->parent[root];
    }
    while ((size_t)dsu->parent[x] != x) {
        size_t next = (size_t)dsu->parent[x];
        dsu->parent[x] = (int)root;
        x = next;
    }
    return root;
}

static int dsu_unite(DSU *dsu, int a, int b) {
    size_t ra = dsu_find(dsu, (size_t)a);
    size_t rb = dsu_find(dsu, (size_t)b);
    if (ra == rb) {
        return 0;
    }
    if (dsu->size[ra] < dsu->size[rb] ||
        (dsu->size[ra] == dsu->size[rb] && ra > rb)) {
        size_t tmp = ra;
        ra = rb;
        rb = tmp;
    }
    dsu->parent[rb] = (int)ra;
    dsu->size[ra] += dsu->size[rb];
    return 1;
}

static int cmp_edge(const void *left, const void *right) {
    const Edge *a = (const Edge *)left;
    const Edge *b = (const Edge *)right;
    if (a->weight != b->weight) {
        return a->weight < b->weight ? -1 : 1;
    }
    int au = a->u < a->v ? a->u : a->v;
    int av = a->u < a->v ? a->v : a->u;
    int bu = b->u < b->v ? b->u : b->v;
    int bv = b->u < b->v ? b->v : b->u;
    if (au != bu) {
        return au < bu ? -1 : 1;
    }
    if (av != bv) {
        return av < bv ? -1 : 1;
    }
    if (a->index != b->index) {
        return a->index < b->index ? -1 : 1;
    }
    return 0;
}

static void heap_push(int64_t *hdist, int *hnode, size_t *size, int64_t d, int node) {
    size_t i = (*size)++;
    hdist[i] = d;
    hnode[i] = node;
    while (i > 0) {
        size_t parent = (i - 1) / 2;
        int less = hdist[i] < hdist[parent] ||
                   (hdist[i] == hdist[parent] && hnode[i] < hnode[parent]);
        if (!less) {
            break;
        }
        int64_t td = hdist[parent];
        hdist[parent] = hdist[i];
        hdist[i] = td;
        int tn = hnode[parent];
        hnode[parent] = hnode[i];
        hnode[i] = tn;
        i = parent;
    }
}

static void heap_pop(int64_t *hdist, int *hnode, size_t *size, int64_t *out_d, int *out_node) {
    *out_d = hdist[0];
    *out_node = hnode[0];
    --(*size);
    if (*size > 0) {
        hdist[0] = hdist[*size];
        hnode[0] = hnode[*size];
        size_t i = 0;
        for (;;) {
            size_t left = 2 * i + 1;
            size_t right = 2 * i + 2;
            size_t smallest = i;
            if (left < *size &&
                (hdist[left] < hdist[smallest] ||
                 (hdist[left] == hdist[smallest] && hnode[left] < hnode[smallest]))) {
                smallest = left;
            }
            if (right < *size &&
                (hdist[right] < hdist[smallest] ||
                 (hdist[right] == hdist[smallest] && hnode[right] < hnode[smallest]))) {
                smallest = right;
            }
            if (smallest == i) {
                break;
            }
            int64_t td = hdist[i];
            hdist[i] = hdist[smallest];
            hdist[smallest] = td;
            int tn = hnode[i];
            hnode[i] = hnode[smallest];
            hnode[smallest] = tn;
            i = smallest;
        }
    }
}

int main(void) {
    int n = 0;
    int m = 0;
    int source = 0;
    if (scanf("%d %d %d", &n, &m, &source) != 3) {
        return 1;
    }
    Edge *edges = NULL;
    int *eu = NULL;
    int *ev = NULL;
    int64_t *ew = NULL;
    int *deg = NULL;
    size_t *fill = NULL;
    AdjEdge **adj = NULL;
    size_t total_entries = (size_t)(m > 0 ? m : 0) * 2;
    if (m > 0) {
        edges = malloc((size_t)m * sizeof(*edges));
        eu = malloc((size_t)m * sizeof(*eu));
        ev = malloc((size_t)m * sizeof(*ev));
        ew = malloc((size_t)m * sizeof(*ew));
        if (edges == NULL || eu == NULL || ev == NULL || ew == NULL) {
            free(edges);
            free(eu);
            free(ev);
            free(ew);
            return 1;
        }
    }
    deg = calloc((size_t)(n > 0 ? n : 1), sizeof(*deg));
    fill = calloc((size_t)(n > 0 ? n : 1), sizeof(*fill));
    adj = calloc((size_t)(n > 0 ? n : 1), sizeof(*adj));
    if (deg == NULL || fill == NULL || adj == NULL) {
        free(deg);
        free(fill);
        free(adj);
        free(edges);
        free(eu);
        free(ev);
        free(ew);
        return 1;
    }
    for (int e = 0; e < m; ++e) {
        int u = 0;
        int v = 0;
        int64_t w = 0;
        if (scanf("%d %d %" SCNd64, &u, &v, &w) != 3) {
            free(deg);
            free(fill);
            free(adj);
            free(edges);
            free(eu);
            free(ev);
            free(ew);
            return 1;
        }
        edges[e].u = u;
        edges[e].v = v;
        edges[e].weight = w;
        edges[e].index = e;
        eu[e] = u;
        ev[e] = v;
        ew[e] = w;
        deg[u]++;
        deg[v]++;
    }
    for (int i = 0; i < n; ++i) {
        if (deg[i] > 0) {
            adj[i] = malloc((size_t)deg[i] * sizeof(*adj[i]));
            if (adj[i] == NULL) {
                for (int j = 0; j < i; ++j) {
                    free(adj[j]);
                }
                free(deg);
                free(fill);
                free(adj);
                free(edges);
                free(eu);
                free(ev);
                free(ew);
                return 1;
            }
        }
    }
    for (int e = 0; e < m; ++e) {
        int u = eu[e];
        int v = ev[e];
        int64_t w = ew[e];
        adj[u][fill[(size_t)u]].to = v;
        adj[u][fill[(size_t)u]].weight = w;
        fill[(size_t)u]++;
        adj[v][fill[(size_t)v]].to = u;
        adj[v][fill[(size_t)v]].weight = w;
        fill[(size_t)v]++;
    }
    for (int i = 0; i < n; ++i) {
        if (deg[i] > 1) {
            qsort(adj[i], (size_t)deg[i], sizeof(*adj[i]), cmp_adj_edge);
        }
    }
    const int64_t INF = INT64_MAX / 4;
    int64_t *dist = NULL;
    int64_t *hdist = NULL;
    int *hnode = NULL;
    if (n > 0) {
        dist = malloc((size_t)n * sizeof(*dist));
        hdist = malloc((total_entries + (size_t)n + 1) * sizeof(*hdist));
        hnode = malloc((total_entries + (size_t)n + 1) * sizeof(*hnode));
        if (dist == NULL || hdist == NULL || hnode == NULL) {
            free(dist);
            free(hdist);
            free(hnode);
            for (int i = 0; i < n; ++i) {
                free(adj[i]);
            }
            free(deg);
            free(fill);
            free(adj);
            free(edges);
            free(eu);
            free(ev);
            free(ew);
            return 1;
        }
        for (int i = 0; i < n; ++i) {
            dist[i] = INF;
        }
    }
    size_t heap_size = 0;
    if (n > 0) {
        dist[source] = 0;
        heap_push(hdist, hnode, &heap_size, 0, source);
    }
    while (heap_size > 0) {
        int64_t d = 0;
        int u = 0;
        heap_pop(hdist, hnode, &heap_size, &d, &u);
        if (d != dist[u]) {
            continue;
        }
        for (int k = 0; k < deg[u]; ++k) {
            int v = adj[u][k].to;
            int64_t w = adj[u][k].weight;
            int64_t nd = d + w;
            if (nd < dist[v]) {
                dist[v] = nd;
                heap_push(hdist, hnode, &heap_size, nd, v);
            }
        }
    }
    DSU dsu;
    dsu.n = (size_t)(n > 0 ? n : 0);
    dsu.parent = NULL;
    dsu.size = NULL;
    int *order_parent = NULL;
    if (m > 0) {
        qsort(edges, (size_t)m, sizeof(*edges), cmp_edge);
    }
    if (n > 0) {
        order_parent = malloc((size_t)n * sizeof(*order_parent));
        dsu.size = malloc((size_t)n * sizeof(*dsu.size));
        if (order_parent == NULL || dsu.size == NULL) {
            free(order_parent);
            free(dsu.size);
            free(dist);
            free(hdist);
            free(hnode);
            for (int i = 0; i < n; ++i) {
                free(adj[i]);
            }
            free(deg);
            free(fill);
            free(adj);
            free(edges);
            free(eu);
            free(ev);
            free(ew);
            return 1;
        }
        dsu.parent = order_parent;
        for (int i = 0; i < n; ++i) {
            dsu.parent[i] = i;
            dsu.size[i] = 1;
        }
    }
    int64_t mst_cost = 0;
    int used = 0;
    for (int e = 0; e < m; ++e) {
        if (dsu_unite(&dsu, edges[e].u, edges[e].v)) {
            mst_cost += edges[e].weight;
            used++;
            if (used == n - 1) {
                break;
            }
        }
    }
    int connected = (n <= 1) || (used == n - 1);
    fputs("dist:", stdout);
    for (int i = 0; i < n; ++i) {
        int64_t value = dist[i];
        printf(" %" PRId64, value == INF ? -1 : value);
    }
    putchar('\n');
    if (connected) {
        printf("mst: %" PRId64 "\n", mst_cost);
    } else {
        fputs("mst: disconnected\n", stdout);
    }
    free(order_parent);
    free(dsu.size);
    free(dist);
    free(hdist);
    free(hnode);
    for (int i = 0; i < n; ++i) {
        free(adj[i]);
    }
    free(deg);
    free(fill);
    free(adj);
    free(edges);
    free(eu);
    free(ev);
    free(ew);
    return 0;
}
