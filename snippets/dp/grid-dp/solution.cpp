#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t rows = 0;
    std::size_t cols = 0;
    if (!(std::cin >> rows >> cols)) {
        return 0;
    }
    if (rows == 0 || cols == 0) {
        std::cout << "IMPOSSIBLE\n";
        return 0;
    }
    const std::int64_t INF = 4'000'000'000'000'000'000LL;
    std::vector<std::vector<std::int64_t>> grid(rows, std::vector<std::int64_t>(cols, 0));
    for (std::size_t i = 0; i < rows; ++i) {
        for (std::size_t j = 0; j < cols; ++j) {
            std::cin >> grid[i][j];
        }
    }
    std::vector<std::vector<std::int64_t>> dp(rows, std::vector<std::int64_t>(cols, INF));
    for (std::size_t i = 0; i < rows; ++i) {
        for (std::size_t j = 0; j < cols; ++j) {
            if (grid[i][j] == -1) {
                continue;
            }
            if (i == 0 && j == 0) {
                dp[i][j] = grid[i][j];
                continue;
            }
            std::int64_t best = INF;
            if (i > 0) {
                best = dp[i - 1][j];
            }
            if (j > 0 && dp[i][j - 1] < best) {
                best = dp[i][j - 1];
            }
            if (best != INF) {
                dp[i][j] = best + grid[i][j];
            }
        }
    }
    if (dp[rows - 1][cols - 1] == INF) {
        std::cout << "IMPOSSIBLE\n";
    } else {
        std::cout << dp[rows - 1][cols - 1] << '\n';
    }
    return 0;
}
