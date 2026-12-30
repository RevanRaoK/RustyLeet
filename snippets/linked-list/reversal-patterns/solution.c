#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int64_t value;
    int64_t next;
} Node;

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1 || n < 0) {
        return 1;
    }
    Node *nodes = NULL;
    if (n > 0) {
        nodes = malloc((size_t)n * sizeof(*nodes));
        if (nodes == NULL) {
            return 1;
        }
    }
    int64_t head = -1;
    int64_t tail = -1;
    for (int64_t i = 0; i < n; ++i) {
        int64_t value = 0;
        if (scanf("%" SCNd64, &value) != 1) {
            free(nodes);
            return 1;
        }
        nodes[i].value = value;
        nodes[i].next = -1;
        if (head == -1) {
            head = i;
        } else {
            nodes[tail].next = i;
        }
        tail = i;
    }
    int64_t k = 0;
    if (scanf("%" SCNd64, &k) != 1) {
        free(nodes);
        return 1;
    }
    if (k > 1) {
        int64_t remaining = n;
        int64_t group_prev = -1;
        while (remaining >= k) {
            int64_t first = (group_prev == -1) ? head : nodes[group_prev].next;
            int64_t prev = -1;
            int64_t curr = first;
            for (int64_t count = 0; count < k; ++count) {
                int64_t next = nodes[curr].next;
                nodes[curr].next = prev;
                prev = curr;
                curr = next;
            }
            if (group_prev == -1) {
                head = prev;
            } else {
                nodes[group_prev].next = prev;
            }
            nodes[first].next = curr;
            group_prev = first;
            remaining -= k;
        }
    }
    for (int64_t curr = head; curr != -1; curr = nodes[curr].next) {
        if (curr != head) {
            putchar(' ');
        }
        printf("%" PRId64, nodes[curr].value);
    }
    putchar('\n');
    free(nodes);
    return 0;
}
