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
    std::vector<std::int64_t> diff(n + 1, 0);
    if (n > 0) {
        diff[0] = a[0];
        for (std::size_t i = 1; i < n; ++i) {
            diff[i] = a[i] - a[i - 1];
        }
    }
    std::size_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    for (std::size_t k = 0; k < q; ++k) {
        std::size_t l = 0;
        std::size_t r = 0;
        std::int64_t delta = 0;
        std::cin >> l >> r >> delta;
        diff[l] += delta;
        diff[r] -= delta;
    }
    std::int64_t running = 0;
    for (std::size_t i = 0; i < n; ++i) {
        running += diff[i];
        a[i] = running;
    }
    for (std::size_t i = 0; i < n; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << a[i];
    }
    std::cout << '\n';
    return 0;
}
