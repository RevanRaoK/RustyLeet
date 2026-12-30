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
    std::vector<std::int64_t> values(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> values[i];
    }
    if (n == 0) {
        std::cout << '\n';
        return 0;
    }
    std::size_t slow = 0;
    for (std::size_t fast = 1; fast < n; ++fast) {
        if (values[fast] != values[slow]) {
            ++slow;
            values[slow] = values[fast];
        }
    }
    for (std::size_t i = 0; i <= slow; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << values[i];
    }
    std::cout << '\n';
    return 0;
}
