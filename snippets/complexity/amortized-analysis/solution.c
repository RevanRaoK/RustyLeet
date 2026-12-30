#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1) {
        return 1;
    }
    if (n < 0) {
        n = 0;
    }
    int64_t capacity = 0;
    int64_t size = 0;
    int64_t copies = 0;
    for (int64_t push = 0; push < n; ++push) {
        if (size == capacity) {
            if (capacity == 0) {
                capacity = 1;
            } else {
                copies += size;
                capacity *= 2;
            }
        }
        ++size;
    }
    printf("%" PRId64 " %" PRId64 "\n", capacity, copies);
    return 0;
}
