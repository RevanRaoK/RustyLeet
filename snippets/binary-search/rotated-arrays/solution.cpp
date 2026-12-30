#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static std::int64_t rotated_search(const std::vector<std::int64_t>& a, std::int64_t target) {
    std::int64_t lo = 0;
    std::int64_t hi = static_cast<std::int64_t>(a.size()) - 1;
    while (lo <= hi) {
        std::int64_t mid = lo + (hi - lo) / 2;
        std::int64_t value = a[static_cast<std::size_t>(mid)];
        if (value == target) {
            return mid;
        }
        std::int64_t left = a[static_cast<std::size_t>(lo)];
        std::int64_t right = a[static_cast<std::size_t>(hi)];
        if (left == value && value == right) {
            ++lo;
            --hi;
        } else if (left <= value) {
            if (left <= target && target < value) {
                hi = mid - 1;
            } else {
                lo = mid + 1;
            }
        } else {
            if (value < target && target <= right) {
                lo = mid + 1;
            } else {
                hi = mid - 1;
            }
        }
    }
    return -1;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::int64_t target = 0;
    if (!(std::cin >> n >> target)) {
        return 0;
    }
    std::vector<std::int64_t> values(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> values[i];
    }
    std::cout << rotated_search(values, target) << '\n';
    return 0;
}
