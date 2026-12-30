#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int64_t *data;
    size_t size;
    size_t capacity;
} MinHeap;

static void heap_init(MinHeap *heap) {
    heap->data = NULL;
    heap->size = 0;
    heap->capacity = 0;
}

static void heap_free(MinHeap *heap) {
    free(heap->data);
    heap->data = NULL;
    heap->size = 0;
    heap->capacity = 0;
}

static int heap_ensure(MinHeap *heap) {
    if (heap->size < heap->capacity) {
        return 1;
    }
    size_t next = heap->capacity == 0 ? 16 : heap->capacity * 2;
    int64_t *grown = realloc(heap->data, next * sizeof(*grown));
    if (grown == NULL) {
        return 0;
    }
    heap->data = grown;
    heap->capacity = next;
    return 1;
}

static void heap_push(MinHeap *heap, int64_t value) {
    if (!heap_ensure(heap)) {
        return;
    }
    size_t i = heap->size++;
    heap->data[i] = value;
    while (i > 0) {
        size_t parent = (i - 1) / 2;
        if (heap->data[parent] <= heap->data[i]) {
            break;
        }
        int64_t tmp = heap->data[parent];
        heap->data[parent] = heap->data[i];
        heap->data[i] = tmp;
        i = parent;
    }
}

static int heap_pop(MinHeap *heap, int64_t *out) {
    if (heap->size == 0) {
        return 0;
    }
    *out = heap->data[0];
    heap->size--;
    if (heap->size > 0) {
        heap->data[0] = heap->data[heap->size];
        size_t i = 0;
        while (1) {
            size_t smallest = i;
            size_t left = 2 * i + 1;
            size_t right = 2 * i + 2;
            if (left < heap->size && heap->data[left] < heap->data[smallest]) {
                smallest = left;
            }
            if (right < heap->size && heap->data[right] < heap->data[smallest]) {
                smallest = right;
            }
            if (smallest == i) {
                break;
            }
            int64_t tmp = heap->data[i];
            heap->data[i] = heap->data[smallest];
            heap->data[smallest] = tmp;
            i = smallest;
        }
    }
    return 1;
}

static void heap_print(const MinHeap *heap) {
    if (heap->size == 0) {
        puts("empty");
        return;
    }
    for (size_t i = 0; i < heap->size; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, heap->data[i]);
    }
    putchar('\n');
}

int main(void) {
    size_t q = 0;
    if (scanf("%zu", &q) != 1) {
        return 0;
    }
    MinHeap heap;
    heap_init(&heap);
    for (size_t i = 0; i < q; ++i) {
        char op[8];
        if (scanf("%7s", op) != 1) {
            break;
        }
        if (strcmp(op, "P") == 0) {
            int64_t x = 0;
            if (scanf("%" SCNd64, &x) != 1) {
                break;
            }
            heap_push(&heap, x);
        } else if (strcmp(op, "O") == 0) {
            int64_t value = 0;
            if (heap_pop(&heap, &value)) {
                printf("%" PRId64 "\n", value);
            } else {
                puts("empty");
            }
        } else if (strcmp(op, "T") == 0) {
            if (heap.size == 0) {
                puts("empty");
            } else {
                printf("%" PRId64 "\n", heap.data[0]);
            }
        } else if (strcmp(op, "A") == 0) {
            heap_print(&heap);
        }
    }
    heap_free(&heap);
    return 0;
}
