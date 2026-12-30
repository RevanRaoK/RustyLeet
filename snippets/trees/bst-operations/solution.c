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
    Node *nodes;
    size_t count;
    size_t capacity;
    int root;
} Bst;

static void bst_init(Bst *tree) {
    tree->nodes = NULL;
    tree->count = 0;
    tree->capacity = 0;
    tree->root = -1;
}

static void bst_free(Bst *tree) {
    free(tree->nodes);
    tree->nodes = NULL;
    tree->count = 0;
    tree->capacity = 0;
    tree->root = -1;
}

static int bst_add(Bst *tree, int64_t value) {
    if (tree->count == tree->capacity) {
        size_t next = tree->capacity == 0 ? 16 : tree->capacity * 2;
        Node *grown = realloc(tree->nodes, next * sizeof(*grown));
        if (grown == NULL) {
            return -1;
        }
        tree->nodes = grown;
        tree->capacity = next;
    }
    int id = (int)tree->count++;
    tree->nodes[id].value = value;
    tree->nodes[id].left = -1;
    tree->nodes[id].right = -1;
    return id;
}

static void bst_insert(Bst *tree, int64_t value) {
    if (tree->root < 0) {
        int id = bst_add(tree, value);
        if (id >= 0) {
            tree->root = id;
        }
        return;
    }
    int cur = tree->root;
    while (1) {
        int64_t current = tree->nodes[cur].value;
        if (value == current) {
            return;
        }
        if (value < current) {
            if (tree->nodes[cur].left < 0) {
                int id = bst_add(tree, value);
                if (id >= 0) {
                    tree->nodes[cur].left = id;
                }
                return;
            }
            cur = tree->nodes[cur].left;
        } else {
            if (tree->nodes[cur].right < 0) {
                int id = bst_add(tree, value);
                if (id >= 0) {
                    tree->nodes[cur].right = id;
                }
                return;
            }
            cur = tree->nodes[cur].right;
        }
    }
}

static int bst_find(const Bst *tree, int64_t value) {
    int cur = tree->root;
    while (cur >= 0) {
        if (value == tree->nodes[cur].value) {
            return cur;
        }
        cur = value < tree->nodes[cur].value ? tree->nodes[cur].left
                                             : tree->nodes[cur].right;
    }
    return -1;
}

static void bst_erase(Bst *tree, int64_t value) {
    int parent = -1;
    int cur = tree->root;
    while (cur >= 0 && tree->nodes[cur].value != value) {
        parent = cur;
        cur = value < tree->nodes[cur].value ? tree->nodes[cur].left
                                             : tree->nodes[cur].right;
    }
    if (cur < 0) {
        return;
    }
    if (tree->nodes[cur].left >= 0 && tree->nodes[cur].right >= 0) {
        int succ_parent = cur;
        int succ = tree->nodes[cur].right;
        while (tree->nodes[succ].left >= 0) {
            succ_parent = succ;
            succ = tree->nodes[succ].left;
        }
        tree->nodes[cur].value = tree->nodes[succ].value;
        int replacement = tree->nodes[succ].right;
        if (succ_parent == cur) {
            tree->nodes[succ_parent].right = replacement;
        } else {
            tree->nodes[succ_parent].left = replacement;
        }
        return;
    }
    int child = tree->nodes[cur].left >= 0 ? tree->nodes[cur].left
                                           : tree->nodes[cur].right;
    if (parent < 0) {
        tree->root = child;
    } else if (tree->nodes[parent].left == cur) {
        tree->nodes[parent].left = child;
    } else {
        tree->nodes[parent].right = child;
    }
}

static void bst_print(const Bst *tree) {
    if (tree->root < 0) {
        puts("empty");
        return;
    }
    int *stack = NULL;
    if (tree->count > 0) {
        stack = malloc(tree->count * sizeof(*stack));
        if (stack == NULL) {
            return;
        }
    }
    int top = 0;
    int cur = tree->root;
    int first = 1;
    while (cur >= 0 || top > 0) {
        while (cur >= 0) {
            stack[top++] = cur;
            cur = tree->nodes[cur].left;
        }
        cur = stack[--top];
        if (!first) {
            putchar(' ');
        }
        first = 0;
        printf("%" PRId64, tree->nodes[cur].value);
        cur = tree->nodes[cur].right;
    }
    putchar('\n');
    free(stack);
}

int main(void) {
    size_t q = 0;
    if (scanf("%zu", &q) != 1) {
        return 0;
    }
    Bst tree;
    bst_init(&tree);
    for (size_t i = 0; i < q; ++i) {
        char op[8];
        if (scanf("%7s", op) != 1) {
            break;
        }
        if (strcmp(op, "P") == 0) {
            bst_print(&tree);
        } else if (strcmp(op, "S") == 0) {
            int64_t x = 0;
            if (scanf("%" SCNd64, &x) != 1) {
                break;
            }
            puts(bst_find(&tree, x) >= 0 ? "yes" : "no");
        } else if (strcmp(op, "I") == 0) {
            int64_t x = 0;
            if (scanf("%" SCNd64, &x) != 1) {
                break;
            }
            bst_insert(&tree, x);
        } else if (strcmp(op, "D") == 0) {
            int64_t x = 0;
            if (scanf("%" SCNd64, &x) != 1) {
                break;
            }
            bst_erase(&tree, x);
        }
    }
    bst_free(&tree);
    return 0;
}
