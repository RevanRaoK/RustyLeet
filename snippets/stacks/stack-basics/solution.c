#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    int64_t q = 0;
    if (scanf("%" SCNd64, &q) != 1 || q < 0) {
        return 1;
    }
    int64_t *stack = NULL;
    if (q > 0) {
        stack = malloc((size_t)q * sizeof(*stack));
        if (stack == NULL) {
            return 1;
        }
    }
    size_t size = 0;
    for (int64_t step = 0; step < q; ++step) {
        char op[8] = {0};
        if (scanf("%7s", op) != 1) {
            free(stack);
            return 1;
        }
        if (strcmp(op, "push") == 0) {
            int64_t value = 0;
            if (scanf("%" SCNd64, &value) != 1) {
                free(stack);
                return 1;
            }
            stack[size++] = value;
        } else if (strcmp(op, "pop") == 0) {
            if (size == 0) {
                printf("empty\n");
            } else {
                --size;
                printf("%" PRId64 "\n", stack[size]);
            }
        } else if (strcmp(op, "top") == 0) {
            if (size == 0) {
                printf("empty\n");
            } else {
                printf("%" PRId64 "\n", stack[size - 1]);
            }
        } else if (strcmp(op, "size") == 0) {
            printf("%zu\n", size);
        }
    }
    for (size_t i = 0; i < size; ++i) {
        if (i > 0) {
            putchar(' ');
        }
        printf("%" PRId64, stack[i]);
    }
    putchar('\n');
    free(stack);
    return 0;
}
