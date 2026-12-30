#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::int64_t capacity = 0;
    if (!(std::cin >> n >> capacity)) {
        return 0;
    }
    std::vector<std::int64_t> dp(static_cast<std::size_t>(capacity) + 1, 0);
    for (std::size_t i = 0; i < n; ++i) {
        std::int64_t weight = 0;
        std::int64_t value = 0;
        std::cin >> weight >> value;
        if (weight < 0 || weight > capacity) {
            continue;
        }
        for (std::int64_t c = capacity; c >= weight; --c) {
            std::int64_t candidate = dp[static_cast<std::size_t>(c - weight)] + value;
            if (candidate > dp[static_cast<std::size_t>(c)]) {
                dp[static_cast<std::size_t>(c)] = candidate;
            }
        }
    }
    std::cout << dp[static_cast<std::size_t>(capacity)] << '\n';
    return 0;
}
