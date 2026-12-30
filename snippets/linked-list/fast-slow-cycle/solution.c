#include <inttypes.h>
#include <stdbool.h>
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
    for (int64_t i = 0; i < n; ++i) {
        if (scanf("%" SCNd64, &nodes[i].value) != 1) {
            free(nodes);
            return 1;
        }
        nodes[i].next = (i + 1 < n) ? i + 1 : -1;
    }
    int64_t pos = 0;
    if (scanf("%" SCNd64, &pos) != 1) {
        free(nodes);
        return 1;
    }
    if (n > 0 && pos >= 0 && pos < n) {
        nodes[n - 1].next = pos;
    }
    int64_t head = (n > 0) ? 0 : -1;
    int64_t slow = head;
    int64_t fast = head;
    bool found = false;
    while (fast != -1 && nodes[fast].next != -1) {
        slow = nodes[slow].next;
        int64_t middle = nodes[fast].next;
        fast = nodes[middle].next;
        if (slow == fast) {
            found = true;
            break;
        }
    }
    if (!found) {
        printf("no cycle\n");
        free(nodes);
        return 0;
    }
    slow = head;
    while (slow != fast) {
        slow = nodes[slow].next;
        fast = nodes[fast].next;
    }
    int64_t entry = 0;
    for (int64_t p = head; p != slow; p = nodes[p].next) {
        ++entry;
    }
    printf("cycle at %" PRId64 "\n", entry);
    free(nodes);
    return 0;
}
