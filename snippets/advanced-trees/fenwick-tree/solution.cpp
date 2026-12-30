#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

class Fenwick {
public:
    explicit Fenwick(const std::vector<std::int64_t>& values) {
        n = static_cast<int>(values.size());
        bit.assign(static_cast<std::size_t>(n + 1), 0);
        for (int i = 1; i <= n; ++i) {
            bit[static_cast<std::size_t>(i)] += values[static_cast<std::size_t>(i - 1)];
            int parent = i + (i & -i);
            if (parent <= n) {
                bit[static_cast<std::size_t>(parent)] += bit[static_cast<std::size_t>(i)];
            }
        }
    }

    void add(int index, std::int64_t delta) {
        for (int i = index + 1; i <= n; i += i & -i) {
            bit[static_cast<std::size_t>(i)] += delta;
        }
    }

    std::int64_t prefix_sum(int count) const {
        std::int64_t result = 0;
        for (int i = count; i > 0; i -= i & -i) {
            result += bit[static_cast<std::size_t>(i)];
        }
        return result;
    }

    std::int64_t range_sum(int left, int right) const {
        return prefix_sum(right + 1) - prefix_sum(left);
    }

private:
    int n = 0;
    std::vector<std::int64_t> bit;
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<std::int64_t> values(static_cast<std::size_t>(n));
    for (int i = 0; i < n; ++i) {
        std::cin >> values[static_cast<std::size_t>(i)];
    }
    Fenwick fenwick(values);
    int q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    for (int i = 0; i < q; ++i) {
        std::string op;
        std::cin >> op;
        if (op == "U") {
            int index = 0;
            std::int64_t delta = 0;
            std::cin >> index >> delta;
            fenwick.add(index, delta);
        } else if (op == "S") {
            int left = 0;
            int right = 0;
            std::cin >> left >> right;
            std::cout << fenwick.range_sum(left, right) << '\n';
        }
    }
    return 0;
}
