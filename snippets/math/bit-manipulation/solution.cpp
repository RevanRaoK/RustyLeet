#include <bit>
#include <cstddef>
#include <cstdint>
#include <iostream>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::uint64_t xor_total = 0;
    std::uint64_t bit_total = 0;
    for (std::size_t i = 0; i < n; ++i) {
        std::uint64_t value = 0;
        if (!(std::cin >> value)) {
            return 0;
        }
        xor_total ^= value;
        bit_total += static_cast<std::uint64_t>(std::popcount(value));
    }
    std::cout << xor_total << ' ' << bit_total << '\n';
    return 0;
}
