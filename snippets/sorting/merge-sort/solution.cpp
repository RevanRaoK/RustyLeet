#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static void merge(std::vector<std::int64_t>& a, std::vector<std::int64_t>& tmp,
                  std::size_t l, std::size_t m, std::size_t r) {
    std::size_t i = l;
    std::size_t j = m;
    std::size_t k = l;
    while (i < m && j < r) {
        if (a[i] <= a[j]) {
            tmp[k] = a[i];
            ++i;
        } else {
            tmp[k] = a[j];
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
}

static void merge_sort(std::vector<std::int64_t>& a, std::vector<std::int64_t>& tmp,
                       std::size_t l, std::size_t r) {
    if (r - l <= 1) {
        return;
    }
    std::size_t m = l + (r - l) / 2;
    merge_sort(a, tmp, l, m);
    merge_sort(a, tmp, m, r);
    merge(a, tmp, l, m, r);
}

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
    std::vector<std::int64_t> tmp(n);
    if (n > 1) {
        merge_sort(a, tmp, 0, n);
    }
    for (std::size_t i = 0; i < n; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << a[i];
    }
    std::cout << '\n';
    return 0;
}
