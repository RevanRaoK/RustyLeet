#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static std::int64_t first_index(const std::vector<std::int64_t>& a, std::int64_t target) {
    std::size_t lo = 0;
    std::size_t hi = a.size();
    while (lo < hi) {
        std::size_t mid = lo + (hi - lo) / 2;
        if (a[mid] < target) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if (lo < a.size() && a[lo] == target) {
        return static_cast<std::int64_t>(lo);
    }
    return -1;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::int64_t target = 0;
    if (!(std::cin >> n >> target)) {
        return 0;
    }
    std::vector<std::int64_t> values(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> values[i];
    }
    std::cout << first_index(values, target) << '\n';
    return 0;
}
