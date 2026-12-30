#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::size_t m = 0;
    if (!(std::cin >> n >> m)) {
        return 0;
    }
    std::vector<std::int64_t> a(n);
    std::vector<std::int64_t> b(m);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> a[i];
    }
    for (std::size_t j = 0; j < m; ++j) {
        std::cin >> b[j];
    }
    std::vector<std::int32_t> prev(m + 1, 0);
    std::vector<std::int32_t> cur(m + 1, 0);
    for (std::size_t i = 1; i <= n; ++i) {
        cur[0] = 0;
        for (std::size_t j = 1; j <= m; ++j) {
            if (a[i - 1] == b[j - 1]) {
                cur[j] = prev[j - 1] + 1;
            } else {
                cur[j] = prev[j] > cur[j - 1] ? prev[j] : cur[j - 1];
            }
        }
        prev.swap(cur);
    }
    std::cout << prev[m] << '\n';
    return 0;
}
