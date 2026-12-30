#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static std::int64_t fib(int n, std::vector<std::int64_t>& memo) {
    if (n <= 1) {
        return n;
    }
    if (memo[static_cast<std::size_t>(n)] != -1) {
        return memo[static_cast<std::size_t>(n)];
    }
    std::int64_t value = fib(n - 1, memo) + fib(n - 2, memo);
    memo[static_cast<std::size_t>(n)] = value;
    return value;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<std::int64_t> memo(static_cast<std::size_t>(n > 1 ? n + 1 : 2), -1);
    std::cout << fib(n, memo) << '\n';
    return 0;
}
