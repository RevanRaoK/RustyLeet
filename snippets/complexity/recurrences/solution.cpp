#include <cstdint>
#include <iostream>

static std::int64_t solve(std::int64_t n) {
    if (n <= 1) {
        return 0;
    }
    std::int64_t left = n / 2;
    std::int64_t right = n - left;
    return solve(left) + solve(right) + n;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    if (n < 0) {
        n = 0;
    }
    std::cout << solve(n) << '\n';
    return 0;
}
