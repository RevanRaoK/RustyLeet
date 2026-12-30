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
    if (a < 0) {
        a = -a;
    }
    if (b < 0) {
        b = -b;
    }
    int64_t g = gcd(a, b);
    int64_t l = (g == 0) ? 0 : (a / g) * b;
    printf("%" PRId64 " %" PRId64 "\n", g, l);
    return 0;
}
