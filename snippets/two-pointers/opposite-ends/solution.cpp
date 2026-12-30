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
    std::int64_t target = 0;
    if (!(std::cin >> target)) {
        return 0;
    }
    std::size_t l = 0;
    std::size_t r = n;
    while (l + 1 < r) {
        std::size_t right = r - 1;
        std::int64_t sum = a[l] + a[right];
        if (sum == target) {
            std::cout << l << ' ' << right << '\n';
            return 0;
        }
        if (sum < target) {
            ++l;
        } else {
            --r;
        }
    }
    std::cout << -1 << '\n';
    return 0;
}
