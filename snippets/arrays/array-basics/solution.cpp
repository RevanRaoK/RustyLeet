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
    std::vector<std::int64_t> a(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> a[i];
    }
    std::int64_t target = 0;
    if (!(std::cin >> target)) {
        return 0;
    }
    std::size_t write = 0;
    for (std::size_t i = 0; i < n; ++i) {
        if (a[i] != target) {
            a[write] = a[i];
            ++write;
        }
    }
    std::cout << write << '\n';
    for (std::size_t i = 0; i < write; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << a[i];
    }
    std::cout << '\n';
    return 0;
}
