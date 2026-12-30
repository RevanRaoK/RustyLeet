#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int64_t value;
    int64_t next;
} Node;

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1 || n < 0) {
        return 1;
    }
    int64_t *initial = NULL;
    if (n > 0) {
        initial = malloc((size_t)n * sizeof(*initial));
        if (initial == NULL) {
            return 1;
        }
        for (int64_t i = 0; i < n; ++i) {
            if (scanf("%" SCNd64, &initial[i]) != 1) {
                free(initial);
                return 1;
            }
        }
    }
    int64_t q = 0;
    if (scanf("%" SCNd64, &q) != 1 || q < 0) {
        free(initial);
        return 1;
    }
    size_t capacity = (size_t)(n + q);
    if (capacity == 0) {
        capacity = 1;
    }
    Node *nodes = malloc(capacity * sizeof(*nodes));
    if (nodes == NULL) {
        free(initial);
        return 1;
    }
    size_t count = 0;
    int64_t head = -1;
    int64_t tail = -1;
    for (int64_t i = 0; i < n; ++i) {
        nodes[count].value = initial[i];
        nodes[count].next = -1;
        if (head == -1) {
            head = (int64_t)count;
        } else {
            nodes[tail].next = (int64_t)count;
        }
        tail = (int64_t)count;
        ++count;
    }
    free(initial);
    for (int64_t step = 0; step < q; ++step) {
        char op[8] = {0};
        if (scanf("%7s", op) != 1) {
            free(nodes);
            return 1;
        }
        if (strcmp(op, "d") == 0) {
            int64_t value = 0;
            if (scanf("%" SCNd64, &value) != 1) {
                free(nodes);
                return 1;
            }
            int64_t prev = -1;
            int64_t curr = head;
            while (curr != -1 && nodes[curr].value != value) {
                prev = curr;
                curr = nodes[curr].next;
            }
            if (curr != -1) {
                if (prev == -1) {
                    head = nodes[curr].next;
                } else {
                    nodes[prev].next = nodes[curr].next;
                }
            }
        } else if (strcmp(op, "i") == 0) {
            int64_t pos = 0;
            int64_t value = 0;
            if (scanf("%" SCNd64 " %" SCNd64, &pos, &value) != 2) {
                free(nodes);
                return 1;
            }
            int64_t prev = -1;
            int64_t curr = head;
            int64_t index = 0;
            while (curr != -1 && index < pos) {
                prev = curr;
                curr = nodes[curr].next;
                ++index;
            }
            size_t fresh = count++;
            nodes[fresh].value = value;
            nodes[fresh].next = curr;
            if (prev == -1) {
                head = (int64_t)fresh;
            } else {
                nodes[prev].next = (int64_t)fresh;
            }
        } else if (strcmp(op, "r") == 0) {
            int64_t prev = -1;
            int64_t curr = head;
            while (curr != -1) {
                int64_t next = nodes[curr].next;
                nodes[curr].next = prev;
                prev = curr;
                curr = next;
            }
            head = prev;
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
