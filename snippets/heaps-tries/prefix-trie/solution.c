#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int next[26];
    bool terminal;
    int subtree;
} Node;

typedef struct {
    Node *nodes;
    size_t count;
    size_t capacity;
} Trie;

static void trie_init(Trie *trie) {
    trie->nodes = NULL;
    trie->count = 0;
    trie->capacity = 0;
}

static void trie_free(Trie *trie) {
    free(trie->nodes);
    trie->nodes = NULL;
    trie->count = 0;
    trie->capacity = 0;
}

static int trie_add(Trie *trie) {
    if (trie->count == trie->capacity) {
        size_t next = trie->capacity == 0 ? 16 : trie->capacity * 2;
        Node *grown = realloc(trie->nodes, next * sizeof(*grown));
        if (grown == NULL) {
            return -1;
        }
        trie->nodes = grown;
        trie->capacity = next;
    }
    int id = (int)trie->count++;
    for (int c = 0; c < 26; ++c) {
        trie->nodes[id].next[c] = -1;
    }
    trie->nodes[id].terminal = false;
    trie->nodes[id].subtree = 0;
    return id;
}

static void trie_insert(Trie *trie, const char *word) {
    size_t len = strlen(word);
    int *path = malloc((len + 1) * sizeof(*path));
    if (path == NULL) {
        return;
    }
    int cur = 0;
    path[0] = cur;
    for (size_t i = 0; i < len; ++i) {
        int c = word[i] - 'a';
        if (c < 0 || c >= 26) {
            free(path);
            return;
        }
        if (trie->nodes[cur].next[c] < 0) {
            int id = trie_add(trie);
            if (id < 0) {
                free(path);
                return;
            }
            trie->nodes[cur].next[c] = id;
        }
        cur = trie->nodes[cur].next[c];
        path[i + 1] = cur;
    }
    if (trie->nodes[cur].terminal) {
        free(path);
        return;
    }
    trie->nodes[cur].terminal = true;
    for (size_t i = 0; i <= len; ++i) {
        trie->nodes[path[i]].subtree++;
    }
    free(path);
}

static bool trie_contains(const Trie *trie, const char *word) {
    int cur = 0;
    for (size_t i = 0; word[i] != '\0'; ++i) {
        int c = word[i] - 'a';
        if (c < 0 || c >= 26 || trie->nodes[cur].next[c] < 0) {
            return false;
        }
        cur = trie->nodes[cur].next[c];
    }
    return trie->nodes[cur].terminal;
}

static int trie_count(const Trie *trie, const char *prefix) {
    int cur = 0;
    for (size_t i = 0; prefix[i] != '\0'; ++i) {
        int c = prefix[i] - 'a';
        if (c < 0 || c >= 26 || trie->nodes[cur].next[c] < 0) {
            return 0;
        }
        cur = trie->nodes[cur].next[c];
    }
    return trie->nodes[cur].subtree;
}

int main(void) {
    size_t q = 0;
    if (scanf("%zu", &q) != 1) {
        return 0;
    }
    Trie trie;
    trie_init(&trie);
    if (trie_add(&trie) < 0) {
        return 1;
    }
    for (size_t i = 0; i < q; ++i) {
        char op[8];
        if (scanf("%7s", op) != 1) {
            break;
        }
        char word[256];
        if (scanf("%255s", word) != 1) {
            break;
        }
        if (strcmp(op, "I") == 0) {
            trie_insert(&trie, word);
        } else if (strcmp(op, "Q") == 0) {
            puts(trie_contains(&trie, word) ? "yes" : "no");
        } else if (strcmp(op, "C") == 0) {
            printf("%d\n", trie_count(&trie, word));
        }
    }
    trie_free(&trie);
    return 0;
}
