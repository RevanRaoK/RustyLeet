#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int n;
    int64_t *bit;
} Fenwick;

static int fenwick_init(Fenwick *fenwick, const int64_t *values, int n) {
    fenwick->n = n;
    fenwick->bit = calloc((size_t)(n + 1), sizeof(*fenwick->bit));
    if (fenwick->bit == NULL) {
        return 0;
    }
    for (int i = 1; i <= n; ++i) {
        fenwick->bit[i] += values[i - 1];
        int parent = i + (i & -i);
        if (parent <= n) {
            fenwick->bit[parent] += fenwick->bit[i];
        }
    }
    return 1;
}

static void fenwick_free(Fenwick *fenwick) {
    free(fenwick->bit);
    fenwick->bit = NULL;
    fenwick->n = 0;
}

static void fenwick_add(Fenwick *fenwick, int index, int64_t delta) {
    for (int i = index + 1; i <= fenwick->n; i += i & -i) {
        fenwick->bit[i] += delta;
    }
}

static int64_t fenwick_prefix(const Fenwick *fenwick, int count) {
    int64_t result = 0;
    for (int i = count; i > 0; i -= i & -i) {
        result += fenwick->bit[i];
    }
    return result;
}

static int64_t fenwick_range(const Fenwick *fenwick, int left, int right) {
    return fenwick_prefix(fenwick, right + 1) - fenwick_prefix(fenwick, left);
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
    Fenwick fenwick;
    if (!fenwick_init(&fenwick, values, n)) {
        free(values);
        return 1;
    }
    free(values);
    int q = 0;
    if (scanf("%d", &q) != 1) {
        fenwick_free(&fenwick);
        return 0;
    }
    for (int i = 0; i < q; ++i) {
        char op[8];
        if (scanf("%7s", op) != 1) {
            break;
        }
        if (strcmp(op, "U") == 0) {
            int index = 0;
            int64_t delta = 0;
            if (scanf("%d %" SCNd64, &index, &delta) != 2) {
                break;
            }
            if (index >= 0 && index < n) {
                fenwick_add(&fenwick, index, delta);
            }
        } else if (strcmp(op, "S") == 0) {
            int left = 0;
            int right = 0;
            if (scanf("%d %d", &left, &right) != 2) {
                break;
            }
            printf("%" PRId64 "\n", fenwick_range(&fenwick, left, right));
        }
    }
    fenwick_free(&fenwick);
    return 0;
}
