#include <cstdint>
#include <iostream>

static std::int64_t power_mod(std::int64_t base, std::int64_t exp,
                              std::int64_t mod) {
    if (exp == 0) {
        return 1 % mod;
    }
    std::int64_t half = power_mod(base, exp / 2, mod);
    std::int64_t result = (half * half) % mod;
    if (exp % 2 != 0) {
        result = (result * (base % mod)) % mod;
    }
    return result;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t base = 0;
    std::int64_t exp = 0;
    std::int64_t mod = 1;
    if (!(std::cin >> base >> exp >> mod)) {
        return 0;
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
    std::cout << power_mod(base, exp, mod) << '\n';
    return 0;
}
