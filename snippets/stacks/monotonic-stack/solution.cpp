#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n) || n < 0) {
        return 0;
    }
    std::vector<std::int64_t> values(static_cast<std::size_t>(n));
    for (std::int64_t i = 0; i < n; ++i) {
        std::cin >> values[static_cast<std::size_t>(i)];
    }
    std::vector<std::int64_t> result(static_cast<std::size_t>(n), -1);
    std::vector<std::size_t> stack;
    stack.reserve(static_cast<std::size_t>(n));
    for (std::size_t i = 0; i < static_cast<std::size_t>(n); ++i) {
        while (!stack.empty() && values[stack.back()] < values[i]) {
            result[stack.back()] = values[i];
            stack.pop_back();
        }
        stack.push_back(i);
    }
    for (std::size_t i = 0; i < result.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << result[i];
    }
    std::cout << '\n';
    return 0;
}
