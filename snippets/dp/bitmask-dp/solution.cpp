#include <bit>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::size_t total = std::size_t{1} << n;
    std::vector<std::vector<std::int64_t>> cost(
        static_cast<std::size_t>(n),
        std::vector<std::int64_t>(static_cast<std::size_t>(n), 0));
    for (int i = 0; i < n; ++i) {
        for (int j = 0; j < n; ++j) {
            std::cin >> cost[static_cast<std::size_t>(i)][static_cast<std::size_t>(j)];
        }
    }
    const std::int64_t INF = 4'000'000'000'000'000'000LL;
    std::vector<std::int64_t> dp(total, INF);
    dp[0] = 0;
    for (std::size_t mask = 0; mask < total; ++mask) {
        if (dp[mask] == INF) {
            continue;
        }
        int slot = std::popcount(static_cast<unsigned int>(mask));
        if (slot >= n) {
            continue;
        }
        for (int job = 0; job < n; ++job) {
            if ((mask & (std::size_t{1} << job)) != 0) {
                continue;
            }
            std::int64_t c = cost[static_cast<std::size_t>(job)][static_cast<std::size_t>(slot)];
            if (c < 0) {
                continue;
            }
            std::size_t next = mask | (std::size_t{1} << job);
            std::int64_t candidate = dp[mask] + c;
            if (candidate < dp[next]) {
                dp[next] = candidate;
            }
        }
    }
    std::int64_t answer = dp[total - 1];
    if (answer == INF) {
        std::cout << "IMPOSSIBLE\n";
    } else {
        std::cout << answer << '\n';
    }
    return 0;
}
