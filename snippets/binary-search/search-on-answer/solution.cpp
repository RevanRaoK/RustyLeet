#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static bool can_ship(const std::vector<std::int64_t>& weights, std::int64_t days,
                     std::int64_t capacity) {
    std::int64_t used_days = 1;
    std::int64_t load = 0;
    for (std::size_t i = 0; i < weights.size(); ++i) {
        if (load + weights[i] > capacity) {
            ++used_days;
            load = weights[i];
        } else {
            load += weights[i];
        }
    }
    return used_days <= days;
}

static std::int64_t min_capacity(const std::vector<std::int64_t>& weights, std::int64_t days) {
    if (weights.empty()) {
        return 0;
    }
    std::int64_t max_weight = weights[0];
    std::int64_t total = 0;
    for (std::size_t i = 0; i < weights.size(); ++i) {
        if (weights[i] > max_weight) {
            max_weight = weights[i];
        }
        total += weights[i];
    }
    std::int64_t lo = max_weight;
    std::int64_t hi = total;
    while (lo < hi) {
        std::int64_t mid = lo + (hi - lo) / 2;
        if (can_ship(weights, days, mid)) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    return lo;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::int64_t days = 0;
    if (!(std::cin >> n >> days)) {
        return 0;
    }
    std::vector<std::int64_t> weights(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::cin >> weights[i];
    }
    std::cout << min_capacity(weights, days) << '\n';
    return 0;
}
