#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

static int64_t solve(int64_t n) {
    if (n <= 1) {
        return 0;
    }
    int64_t left = n / 2;
    int64_t right = n - left;
    return solve(left) + solve(right) + n;
}

int main(void) {
    int64_t n = 0;
    if (scanf("%" SCNd64, &n) != 1) {
        return 1;
    }
    if (n < 0) {
        n = 0;
    }
    printf("%" PRId64 "\n", solve(n));
    return 0;
}
