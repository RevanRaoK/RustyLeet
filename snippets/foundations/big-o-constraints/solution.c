#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

static int64_t floor_log2(int64_t n) {
    int64_t lg = 0;
    while (n > 1) {
        n >>= 1;
        ++lg;
    }
    return lg;
}

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1) {
        return 1;
    }
    int64_t lg = floor_log2(n);
    printf("%" PRId64 " %" PRId64 " %" PRId64 " %" PRId64 "\n",
           lg, n, n * lg, n * n);
    return 0;
}
