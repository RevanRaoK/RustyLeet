#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<std::int64_t> values(static_cast<std::size_t>(n));
    for (std::int64_t i = 0; i < n; ++i) {
        std::cin >> values[static_cast<std::size_t>(i)];
    }
    std::int64_t target = 0;
    std::cin >> target;
    std::int64_t lo = 0;
    std::int64_t hi = n - 1;
    std::int64_t answer = n;
    while (lo <= hi) {
        std::int64_t mid = lo + (hi - lo) / 2;
        if (values[static_cast<std::size_t>(mid)] < target) {
            lo = mid + 1;
        } else {
            answer = mid;
            hi = mid - 1;
        }
    }
    std::cout << answer << '\n';
    return 0;
}
