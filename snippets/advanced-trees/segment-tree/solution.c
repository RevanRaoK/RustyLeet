#include <inttypes.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int n;
    int64_t *sum;
    int64_t *minimum;
} SegmentTree;

static void build(SegmentTree *tree, int node, int l, int r, const int64_t *values) {
    if (l == r) {
        tree->sum[node] = values[l];
        tree->minimum[node] = values[l];
        return;
    }
    int mid = l + (r - l) / 2;
    build(tree, node * 2, l, mid, values);
    build(tree, node * 2 + 1, mid + 1, r, values);
    tree->sum[node] = tree->sum[node * 2] + tree->sum[node * 2 + 1];
    tree->minimum[node] = tree->minimum[node * 2] < tree->minimum[node * 2 + 1]
                              ? tree->minimum[node * 2]
                              : tree->minimum[node * 2 + 1];
}

static void update(SegmentTree *tree, int node, int l, int r, int index, int64_t value) {
    if (l == r) {
        tree->sum[node] = value;
        tree->minimum[node] = value;
        return;
    }
    int mid = l + (r - l) / 2;
    if (index <= mid) {
        update(tree, node * 2, l, mid, index, value);
    } else {
        update(tree, node * 2 + 1, mid + 1, r, index, value);
    }
    tree->sum[node] = tree->sum[node * 2] + tree->sum[node * 2 + 1];
    tree->minimum[node] = tree->minimum[node * 2] < tree->minimum[node * 2 + 1]
                              ? tree->minimum[node * 2]
                              : tree->minimum[node * 2 + 1];
}

static int64_t query_sum(const SegmentTree *tree, int node, int l, int r, int ql, int qr) {
    if (ql <= l && r <= qr) {
        return tree->sum[node];
    }
    int mid = l + (r - l) / 2;
    int64_t result = 0;
    if (ql <= mid) {
        result += query_sum(tree, node * 2, l, mid, ql, qr);
    }
    if (qr > mid) {
        result += query_sum(tree, node * 2 + 1, mid + 1, r, ql, qr);
    }
    return result;
}

static int64_t query_min(const SegmentTree *tree, int node, int l, int r, int ql, int qr) {
    if (ql <= l && r <= qr) {
        return tree->minimum[node];
    }
    int mid = l + (r - l) / 2;
    int64_t result = INT64_MAX;
    if (ql <= mid) {
        int64_t left = query_min(tree, node * 2, l, mid, ql, qr);
        if (left < result) {
            result = left;
        }
    }
    if (qr > mid) {
        int64_t right = query_min(tree, node * 2 + 1, mid + 1, r, ql, qr);
        if (right < result) {
            result = right;
        }
    }
    return result;
}

int main(void) {
    int n = 0;
    if (scanf("%d", &n) != 1) {
        return 0;
    }
    if (n < 0) {
        return 1;
    }
    int64_t *values = NULL;
    if (n > 0) {
        values = malloc((size_t)n * sizeof(*values));
        if (values == NULL) {
            return 1;
        }
        for (int i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &values[i]) != 1) {
                free(values);
                return 1;
            }
        }
    }
    SegmentTree tree;
    tree.n = n;
    tree.sum = calloc((size_t)(4 * n + 4), sizeof(*tree.sum));
    tree.minimum = malloc((size_t)(4 * n + 4) * sizeof(*tree.minimum));
    if (tree.sum == NULL || tree.minimum == NULL) {
        free(tree.sum);
        free(tree.minimum);
        free(values);
        return 1;
    }
    for (int i = 0; i < 4 * n + 4; ++i) {
        tree.minimum[i] = INT64_MAX;
    }
    if (n > 0) {
        build(&tree, 1, 0, n - 1, values);
    }
    int q = 0;
    if (scanf("%d", &q) != 1) {
        free(tree.sum);
        free(tree.minimum);
        free(values);
        return 0;
    }
    for (int i = 0; i < q; ++i) {
        char op[8];
        if (scanf("%7s", op) != 1) {
            break;
        }
        if (strcmp(op, "U") == 0) {
            int index = 0;
            int64_t value = 0;
            if (scanf("%d %" SCNd64, &index, &value) != 2) {
                break;
            }
            if (n > 0 && index >= 0 && index < n) {
                update(&tree, 1, 0, n - 1, index, value);
            }
        } else if (strcmp(op, "S") == 0) {
            int left = 0;
            int right = 0;
            if (scanf("%d %d", &left, &right) != 2) {
                break;
            }
            int64_t result = n > 0 ? query_sum(&tree, 1, 0, n - 1, left, right) : 0;
            printf("%" PRId64 "\n", result);
        } else if (strcmp(op, "M") == 0) {
            int left = 0;
            int right = 0;
            if (scanf("%d %d", &left, &right) != 2) {
                break;
            }
            int64_t result = n > 0 ? query_min(&tree, 1, 0, n - 1, left, right) : INT64_MAX;
            printf("%" PRId64 "\n", result);
        }
    }
    free(tree.sum);
    free(tree.minimum);
    free(values);
    return 0;
}
