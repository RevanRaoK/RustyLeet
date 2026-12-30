#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static void emit_subset(const std::vector<std::int64_t>& current) {
    for (std::size_t i = 0; i < current.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << current[i];
    }
    std::cout << '\n';
}

static void enumerate(const std::vector<std::int64_t>& values, std::size_t start,
                      std::vector<std::int64_t>& current) {
    emit_subset(current);
    for (std::size_t i = start; i < values.size(); ++i) {
        current.push_back(values[i]);
        enumerate(values, i + 1, current);
        current.pop_back();
    }
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<std::int64_t> values;
    values.reserve(n);
    for (std::size_t i = 0; i < n; ++i) {
        std::int64_t value = 0;
        std::cin >> value;
        values.push_back(value);
    }
    std::sort(values.begin(), values.end());
    values.erase(std::unique(values.begin(), values.end()), values.end());
    std::vector<std::int64_t> current;
    enumerate(values, 0, current);
    return 0;
}
