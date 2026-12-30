#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

static int64_t gcd(int64_t a, int64_t b) {
    if (b == 0) {
        return a;
    }
    return gcd(b, a % b);
}

int main(void) {
    int64_t a = 0;
    int64_t b = 0;
    if (scanf("%" SCNd64 " %" SCNd64, &a, &b) != 2) {
        return 1;
    }
    if (a < 0 || b < 0) {
        return 1;
    }
    printf("%" PRId64 "\n", gcd(a, b));
    return 0;
}
