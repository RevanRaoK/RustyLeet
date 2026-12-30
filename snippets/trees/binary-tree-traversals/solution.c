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

static void preorder(const Node *nodes, int id, int64_t *out, size_t *len) {
    if (id < 0) {
        return;
    }
    out[(*len)++] = nodes[id].value;
    preorder(nodes, nodes[id].left, out, len);
    preorder(nodes, nodes[id].right, out, len);
}

static void inorder(const Node *nodes, int id, int64_t *out, size_t *len) {
    if (id < 0) {
        return;
    }
    inorder(nodes, nodes[id].left, out, len);
    out[(*len)++] = nodes[id].value;
    inorder(nodes, nodes[id].right, out, len);
}

static void postorder(const Node *nodes, int id, int64_t *out, size_t *len) {
    if (id < 0) {
        return;
    }
    postorder(nodes, nodes[id].left, out, len);
    postorder(nodes, nodes[id].right, out, len);
    out[(*len)++] = nodes[id].value;
}

static void print_line(const int64_t *values, size_t len) {
    for (size_t i = 0; i < len; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, values[i]);
    }
    putchar('\n');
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
    int64_t *pre = NULL;
    int64_t *in = NULL;
    int64_t *post = NULL;
    int64_t *level = NULL;
    if (count > 0) {
        pre = malloc(count * sizeof(*pre));
        in = malloc(count * sizeof(*in));
        post = malloc(count * sizeof(*post));
        level = malloc(count * sizeof(*level));
        if (pre == NULL || in == NULL || post == NULL || level == NULL) {
            free(pre);
            free(in);
            free(post);
            free(level);
            free(nodes);
            return 1;
        }
        size_t len = 0;
        preorder(nodes, root, pre, &len);
        len = 0;
        inorder(nodes, root, in, &len);
        len = 0;
        postorder(nodes, root, post, &len);
        int *queue = malloc(count * sizeof(*queue));
        if (queue == NULL) {
            free(pre);
            free(in);
            free(post);
            free(level);
            free(nodes);
            return 1;
        }
        len = 0;
        size_t head = 0;
        size_t tail = 0;
        queue[tail++] = root;
        while (head < tail) {
            int cur = queue[head++];
            level[len++] = nodes[cur].value;
            if (nodes[cur].left >= 0) {
                queue[tail++] = nodes[cur].left;
            }
            if (nodes[cur].right >= 0) {
                queue[tail++] = nodes[cur].right;
            }
        }
        free(queue);
    }
    print_line(pre, count);
    print_line(in, count);
    print_line(post, count);
    print_line(level, count);
    free(pre);
    free(in);
    free(post);
    free(level);
    free(nodes);
    return 0;
}
