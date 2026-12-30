#include <cstddef>
#include <cstdint>
#include <iostream>
#include <utility>
#include <vector>

static void quick_sort(std::vector<std::int64_t>& a, int lo, int hi) {
    if (lo >= hi) {
        return;
    }
    int mid = lo + (hi - lo) / 2;
    std::int64_t x = a[static_cast<std::size_t>(lo)];
    std::int64_t y = a[static_cast<std::size_t>(mid)];
    std::int64_t z = a[static_cast<std::size_t>(hi)];
    if (x > y) {
        std::swap(x, y);
    }
    if (y > z) {
        std::swap(y, z);
    }
    if (x > y) {
        std::swap(x, y);
    }
    std::int64_t pivot = y;
    int lt = lo;
    int i = lo;
    int gt = hi;
    while (i <= gt) {
        if (a[static_cast<std::size_t>(i)] < pivot) {
            std::swap(a[static_cast<std::size_t>(lt)], a[static_cast<std::size_t>(i)]);
            ++lt;
            ++i;
        } else if (a[static_cast<std::size_t>(i)] > pivot) {
            std::swap(a[static_cast<std::size_t>(gt)], a[static_cast<std::size_t>(i)]);
            --gt;
        } else {
            ++i;
        }
    }
    if (lo < lt) {
        quick_sort(a, lo, lt - 1);
    }
    if (gt < hi) {
        quick_sort(a, gt + 1, hi);
    }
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
    if (n > 1) {
        quick_sort(values, 0, static_cast<int>(n) - 1);
    }
    for (std::size_t i = 0; i < n; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << values[i];
    }
    std::cout << '\n';
    return 0;
}
