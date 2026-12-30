#include <algorithm>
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
    std::vector<std::int64_t> durations(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> durations[i];
    }
    std::vector<std::size_t> order(n);
    for (std::size_t i = 0; i < n; ++i) {
        order[i] = i;
    }
    std::stable_sort(order.begin(), order.end(), [&](std::size_t a, std::size_t b) {
        if (durations[a] != durations[b]) {
            return durations[a] < durations[b];
        }
        return a < b;
    });
    std::int64_t total = 0;
    std::int64_t elapsed = 0;
    for (std::size_t i = 0; i < n; ++i) {
        elapsed += durations[order[i]];
        total += elapsed;
    }
    std::cout << total << '\n';
    for (std::size_t i = 0; i < n; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << (order[i] + 1);
    }
    std::cout << '\n';
    return 0;
}
