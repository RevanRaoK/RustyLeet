#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

static uint64_t popcount(uint64_t value) {
    uint64_t count = 0;
    while (value != 0) {
        count += value & 1u;
        value >>= 1;
    }
    return count;
}

int main(void) {
    uint64_t n = 0;
    if (scanf("%" SCNu64, &n) != 1) {
        return 1;
    }
    uint64_t xor_total = 0;
    uint64_t bit_total = 0;
    for (uint64_t i = 0; i < n; ++i) {
        uint64_t value = 0;
        if (scanf("%" SCNu64, &value) != 1) {
            return 1;
        }
        xor_total ^= value;
        bit_total += popcount(value);
    }
    printf("%" PRIu64 " %" PRIu64 "\n", xor_total, bit_total);
    return 0;
}
