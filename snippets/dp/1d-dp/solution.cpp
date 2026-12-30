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
    const std::int64_t INF = 4'000'000'000'000'000'000LL;
    std::vector<std::int64_t> cost(n + 1, 0);
    for (std::size_t i = 1; i <= n; ++i) {
        std::cin >> cost[i];
    }
    std::vector<std::int64_t> dp(n + 1, INF);
    dp[0] = 0;
    for (std::size_t i = 1; i <= n; ++i) {
        if (cost[i] == -1) {
            continue;
        }
        std::int64_t best = dp[i - 1];
        if (i >= 2 && dp[i - 2] < best) {
            best = dp[i - 2];
        }
        if (best != INF) {
            dp[i] = best + cost[i];
        }
    }
    if (dp[n] == INF) {
        std::cout << "IMPOSSIBLE\n";
    } else {
        std::cout << dp[n] << '\n';
    }
    return 0;
}
