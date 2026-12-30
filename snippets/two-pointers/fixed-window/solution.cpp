#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<std::int64_t> a(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> a[i];
    }
    std::int64_t k = 0;
    if (!(std::cin >> k)) {
        return 0;
    }
    if (k <= 0 || static_cast<std::size_t>(k) > n) {
        std::cout << "none\n";
        return 0;
    }
    std::size_t width = static_cast<std::size_t>(k);
    std::int64_t current = 0;
    for (std::size_t i = 0; i < width; ++i) {
        current += a[i];
    }
    std::int64_t best = current;
    for (std::size_t right = width; right < n; ++right) {
        current += a[right] - a[right - width];
        if (current > best) {
            best = current;
        }
    }
    std::cout << best << '\n';
    return 0;
}
