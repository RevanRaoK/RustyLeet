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

typedef struct {
    int64_t sum;
    int64_t count;
    int height;
    int diameter;
} Stats;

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

static Stats dfs(const Node *nodes, int id) {
    Stats result = {0, 0, -1, 0};
    if (id < 0) {
        return result;
    }
    Stats left = dfs(nodes, nodes[id].left);
    Stats right = dfs(nodes, nodes[id].right);
    result.sum = nodes[id].value + left.sum + right.sum;
    result.count = 1 + left.count + right.count;
    int left_arm = left.count > 0 ? left.height + 1 : 0;
    int right_arm = right.count > 0 ? right.height + 1 : 0;
    result.height = left_arm > right_arm ? left_arm : right_arm;
    result.diameter = left.diameter > right.diameter ? left.diameter : right.diameter;
    int through = left_arm + right_arm;
    if (through > result.diameter) {
        result.diameter = through;
    }
    return result;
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
    Stats stats = {0, 0, -1, 0};
    if (root >= 0) {
        stats = dfs(nodes, root);
    }
    int max_depth = stats.count > 0 ? stats.height + 1 : 0;
    printf("max_depth=%d nodes=%" PRId64 " sum=%" PRId64 " diameter=%d\n",
           max_depth, stats.count, stats.sum, stats.diameter);
    free(nodes);
    return 0;
}
