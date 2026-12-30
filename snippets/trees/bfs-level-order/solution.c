#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int64_t value;
    int left;
    int right;
} Node;

static int build_tree(Node *nodes, size_t slots, int *root, size_t *count) {
    int *slot_of = NULL;
    if (slots > 0) {
        slot_of = malloc(slots * sizeof(*slot_of));
        if (slot_of == NULL) {
            return 0;
        }
        for (size_t i = 0; i < slots; ++i) {
            slot_of[i] = -1;
        }
    }
    *count = 0;
    *root = -1;
    for (size_t i = 0; i < slots; ++i) {
        char token[64];
        if (scanf("%63s", token) != 1) {
            free(slot_of);
            return 0;
        }
        if (strcmp(token, "null") == 0) {
            continue;
        }
        if (i > 0 && slot_of[(i - 1) / 2] == -1) {
            continue;
        }
        int id = (int)(*count);
        nodes[id].value = strtoll(token, NULL, 10);
        nodes[id].left = -1;
        nodes[id].right = -1;
        (*count)++;
        slot_of[i] = id;
        if (i == 0) {
            *root = id;
        } else {
            int parent = slot_of[(i - 1) / 2];
            if (i % 2 == 1) {
                nodes[parent].left = id;
            } else {
                nodes[parent].right = id;
            }
        }
    }
    free(slot_of);
    return 1;
}

int main(void) {
    size_t slots = 0;
    if (scanf("%zu", &slots) != 1) {
        return 0;
    }
    Node *nodes = NULL;
    if (slots > 0) {
        nodes = malloc(slots * sizeof(*nodes));
        if (nodes == NULL) {
            return 1;
        }
    }
    int root = -1;
    size_t count = 0;
    if (!build_tree(nodes, slots, &root, &count)) {
        free(nodes);
        return 1;
    }
    int *order = NULL;
    size_t *widths = NULL;
    if (count > 0) {
        order = malloc(count * sizeof(*order));
        widths = malloc(count * sizeof(*widths));
        if (order == NULL || widths == NULL) {
            free(order);
            free(widths);
            free(nodes);
            return 1;
        }
    }
    size_t head = 0;
    size_t tail = 0;
    size_t level_count = 0;
    if (root >= 0) {
        order[tail++] = root;
    }
    while (head < tail) {
        size_t width = tail - head;
        widths[level_count++] = width;
        for (size_t k = 0; k < width; ++k) {
            int cur = order[head++];
            if (nodes[cur].left >= 0) {
                order[tail++] = nodes[cur].left;
            }
            if (nodes[cur].right >= 0) {
                order[tail++] = nodes[cur].right;
            }
        }
    }
    printf("levels=%zu\n", level_count);
    size_t pos = 0;
    for (size_t d = 0; d < level_count; ++d) {
        printf("level %zu:", d);
        for (size_t k = 0; k < widths[d]; ++k) {
            printf(" %" PRId64, nodes[order[pos++]].value);
        }
        putchar('\n');
    }
    free(order);
    free(widths);
    free(nodes);
    return 0;
}
