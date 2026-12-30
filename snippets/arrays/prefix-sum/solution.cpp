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
    std::vector<std::int64_t> prefix(n + 1, 0);
    for (std::size_t i = 0; i < n; ++i) {
        prefix[i + 1] = prefix[i] + a[i];
    }
    std::size_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    for (std::size_t k = 0; k < q; ++k) {
        std::size_t l = 0;
        std::size_t r = 0;
        std::cin >> l >> r;
        std::cout << prefix[r] - prefix[l] << '\n';
    }
    return 0;
}
