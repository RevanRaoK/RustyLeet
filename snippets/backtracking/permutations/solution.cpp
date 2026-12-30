#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

static void emit_permutation(const std::vector<std::int64_t>& current) {
    for (std::size_t i = 0; i < current.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << current[i];
    }
    std::cout << '\n';
}

static void permute(const std::vector<std::int64_t>& values,
                    std::vector<char>& used,
                    std::vector<std::int64_t>& current) {
    if (current.size() == values.size()) {
        emit_permutation(current);
        return;
    }
    for (std::size_t i = 0; i < values.size(); ++i) {
        if (used[i]) {
            continue;
        }
        used[i] = 1;
        current.push_back(values[i]);
        permute(values, used, current);
        current.pop_back();
        used[i] = 0;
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
    std::vector<char> used(values.size(), 0);
    std::vector<std::int64_t> current;
    permute(values, used, current);
    return 0;
}
