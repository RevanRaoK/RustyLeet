#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    int64_t q = 0;
    if (scanf("%" SCNd64, &q) != 1 || q < 0) {
        return 1;
    }
    size_t capacity = (size_t)(q + 1);
    int64_t *data = malloc(capacity * sizeof(*data));
    if (data == NULL) {
        return 1;
    }
    size_t head = 0;
    size_t length = 0;
    for (int64_t step = 0; step < q; ++step) {
        char op[16] = {0};
        if (scanf("%15s", op) != 1) {
            free(data);
            return 1;
        }
        if (strcmp(op, "push_front") == 0) {
            int64_t value = 0;
            if (scanf("%" SCNd64, &value) != 1) {
                free(data);
                return 1;
            }
            head = (head + capacity - 1) % capacity;
            data[head] = value;
            ++length;
        } else if (strcmp(op, "push_back") == 0) {
            int64_t value = 0;
            if (scanf("%" SCNd64, &value) != 1) {
                free(data);
                return 1;
            }
            data[(head + length) % capacity] = value;
            ++length;
        } else if (strcmp(op, "pop_front") == 0) {
            if (length == 0) {
                printf("empty\n");
            } else {
                printf("%" PRId64 "\n", data[head]);
                head = (head + 1) % capacity;
                --length;
            }
        } else if (strcmp(op, "pop_back") == 0) {
            if (length == 0) {
                printf("empty\n");
            } else {
                --length;
                printf("%" PRId64 "\n", data[(head + length) % capacity]);
            }
        } else if (strcmp(op, "front") == 0) {
            if (length == 0) {
                printf("empty\n");
            } else {
                printf("%" PRId64 "\n", data[head]);
            }
        } else if (strcmp(op, "back") == 0) {
            if (length == 0) {
                printf("empty\n");
            } else {
                printf("%" PRId64 "\n", data[(head + length - 1) % capacity]);
            }
        } else if (strcmp(op, "size") == 0) {
            printf("%zu\n", length);
        }
    }
    for (size_t i = 0; i < length; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, data[(head + i) % capacity]);
    }
    putchar('\n');
    free(data);
    return 0;
}
