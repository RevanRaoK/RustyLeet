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
    std::int64_t limit = 0;
    if (!(std::cin >> limit)) {
        return 0;
    }
    std::size_t left = 0;
    std::int64_t total = 0;
    std::size_t best_len = 0;
    std::size_t best_left = 0;
    for (std::size_t right = 0; right < n; ++right) {
        total += a[right];
        while (total > limit && left <= right) {
            total -= a[left];
            ++left;
        }
        std::size_t length = (left <= right) ? right - left + 1 : 0;
        if (length > best_len) {
            best_len = length;
            best_left = left;
        }
    }
    std::cout << best_len << ' ' << best_left << '\n';
    return 0;
}
