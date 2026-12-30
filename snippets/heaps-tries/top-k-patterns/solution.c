#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static void sift_down(int64_t *heap, size_t size, size_t i) {
    while (1) {
        size_t smallest = i;
        size_t left = 2 * i + 1;
        size_t right = 2 * i + 2;
        if (left < size && heap[left] < heap[smallest]) {
            smallest = left;
        }
        if (right < size && heap[right] < heap[smallest]) {
            smallest = right;
        }
        if (smallest == i) {
            break;
        }
        int64_t tmp = heap[i];
        heap[i] = heap[smallest];
        heap[smallest] = tmp;
        i = smallest;
    }
}

static int compare_desc(const void *a, const void *b) {
    int64_t left = *(const int64_t *)a;
    int64_t right = *(const int64_t *)b;
    if (left > right) {
        return -1;
    }
    if (left < right) {
        return 1;
    }
    return 0;
}

int main(void) {
    size_t n = 0;
    int64_t k_input = 0;
    if (scanf("%zu %" SCNd64, &n, &k_input) != 2) {
        return 0;
    }
    size_t k = k_input > 0 ? (size_t)k_input : 0;
    if (k > n) {
        k = n;
    }
    int64_t *heap = NULL;
    if (k > 0) {
        heap = malloc(k * sizeof(*heap));
        if (heap == NULL) {
            return 1;
        }
    }
    size_t size = 0;
    for (size_t i = 0; i < n; ++i) {
        int64_t value = 0;
        if (scanf("%" SCNd64, &value) != 1) {
            break;
        }
        if (size < k) {
            heap[size] = value;
            size_t pos = size++;
            while (pos > 0) {
                size_t parent = (pos - 1) / 2;
                if (heap[parent] <= heap[pos]) {
                    break;
                }
                int64_t tmp = heap[parent];
                heap[parent] = heap[pos];
                heap[pos] = tmp;
                pos = parent;
            }
        } else if (k > 0 && value > heap[0]) {
            heap[0] = value;
            sift_down(heap, size, 0);
        }
    }
    if (size > 1) {
        qsort(heap, size, sizeof(*heap), compare_desc);
    }
    for (size_t i = 0; i < size; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, heap[i]);
    }
    putchar('\n');
    free(heap);
    return 0;
}
