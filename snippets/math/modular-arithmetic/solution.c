#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

static int64_t power_mod(int64_t base, int64_t exp, int64_t mod) {
    if (exp == 0) {
        return 1 % mod;
    }
    int64_t half = power_mod(base, exp / 2, mod);
    int64_t result = (half * half) % mod;
    if (exp % 2 != 0) {
        result = (result * (base % mod)) % mod;
    }
    return result;
}

int main(void) {
    int64_t base = 0;
    int64_t exp = 0;
    int64_t mod = 1;
    if (scanf("%" SCNd64 " %" SCNd64 " %" SCNd64, &base, &exp, &mod) != 3) {
        return 1;
    }
    if (mod <= 0) {
        mod = 1;
    }
    if (base < 0) {
        base %= mod;
        if (base < 0) {
            base += mod;
        }
    }
    printf("%" PRId64 "\n", power_mod(base, exp, mod));
    return 0;
}
