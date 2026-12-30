#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static std::int64_t sort_count(std::vector<std::int64_t>& a, std::vector<std::int64_t>& tmp,
                               std::size_t l, std::size_t r) {
    if (r - l <= 1) {
        return 0;
    }
    std::size_t m = l + (r - l) / 2;
    std::int64_t inversions = sort_count(a, tmp, l, m) + sort_count(a, tmp, m, r);
    std::size_t i = l;
    std::size_t j = m;
    std::size_t k = l;
    while (i < m && j < r) {
        if (a[i] <= a[j]) {
            tmp[k] = a[i];
            ++i;
        } else {
            tmp[k] = a[j];
            inversions += static_cast<std::int64_t>(m - i);
            ++j;
        }
        ++k;
    }
    while (i < m) {
        tmp[k] = a[i];
        ++i;
        ++k;
    }
    while (j < r) {
        tmp[k] = a[j];
        ++j;
        ++k;
    }
    for (std::size_t t = l; t < r; ++t) {
        a[t] = tmp[t];
    }
    return inversions;
}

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
    std::int64_t count = 0;
    if (n > 1) {
        std::vector<std::int64_t> tmp(n);
        count = sort_count(values, tmp, 0, n);
    }
    std::cout << count << '\n';
    return 0;
}
