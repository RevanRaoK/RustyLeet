#include <algorithm>
#include <climits>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

class SegmentTree {
public:
    explicit SegmentTree(const std::vector<std::int64_t>& values) {
        n = static_cast<int>(values.size());
        sum.assign(static_cast<std::size_t>(4 * n + 4), 0);
        minimum.assign(static_cast<std::size_t>(4 * n + 4), LLONG_MAX);
        if (n > 0) {
            build(1, 0, n - 1, values);
        }
    }

    void update(int index, std::int64_t value) {
        if (n <= 0 || index < 0 || index >= n) {
            return;
        }
        update(1, 0, n - 1, index, value);
    }

    std::int64_t query_sum(int left, int right) const {
        if (n <= 0) {
            return 0;
        }
        return query_sum(1, 0, n - 1, left, right);
    }

    std::int64_t query_min(int left, int right) const {
        if (n <= 0) {
            return LLONG_MAX;
        }
        return query_min(1, 0, n - 1, left, right);
    }

private:
    int n = 0;
    std::vector<std::int64_t> sum;
    std::vector<std::int64_t> minimum;

    void build(int node, int l, int r, const std::vector<std::int64_t>& values) {
        if (l == r) {
            sum[static_cast<std::size_t>(node)] = values[static_cast<std::size_t>(l)];
            minimum[static_cast<std::size_t>(node)] = values[static_cast<std::size_t>(l)];
            return;
        }
        int mid = l + (r - l) / 2;
        build(node * 2, l, mid, values);
        build(node * 2 + 1, mid + 1, r, values);
        pull(node);
    }

    void pull(int node) {
        sum[static_cast<std::size_t>(node)] =
            sum[static_cast<std::size_t>(node * 2)] +
            sum[static_cast<std::size_t>(node * 2 + 1)];
        minimum[static_cast<std::size_t>(node)] =
            std::min(minimum[static_cast<std::size_t>(node * 2)],
                     minimum[static_cast<std::size_t>(node * 2 + 1)]);
    }

    void update(int node, int l, int r, int index, std::int64_t value) {
        if (l == r) {
            sum[static_cast<std::size_t>(node)] = value;
            minimum[static_cast<std::size_t>(node)] = value;
            return;
        }
        int mid = l + (r - l) / 2;
        if (index <= mid) {
            update(node * 2, l, mid, index, value);
        } else {
            update(node * 2 + 1, mid + 1, r, index, value);
        }
        pull(node);
    }

    std::int64_t query_sum(int node, int l, int r, int ql, int qr) const {
        if (ql <= l && r <= qr) {
            return sum[static_cast<std::size_t>(node)];
        }
        int mid = l + (r - l) / 2;
        std::int64_t result = 0;
        if (ql <= mid) {
            result += query_sum(node * 2, l, mid, ql, qr);
        }
        if (qr > mid) {
            result += query_sum(node * 2 + 1, mid + 1, r, ql, qr);
        }
        return result;
    }

    std::int64_t query_min(int node, int l, int r, int ql, int qr) const {
        if (ql <= l && r <= qr) {
            return minimum[static_cast<std::size_t>(node)];
        }
        int mid = l + (r - l) / 2;
        std::int64_t result = LLONG_MAX;
        if (ql <= mid) {
            result = std::min(result, query_min(node * 2, l, mid, ql, qr));
        }
        if (qr > mid) {
            result = std::min(result, query_min(node * 2 + 1, mid + 1, r, ql, qr));
        }
        return result;
    }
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
    SegmentTree tree(values);
    int q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    for (int i = 0; i < q; ++i) {
        std::string op;
        std::cin >> op;
        if (op == "U") {
            int index = 0;
            std::int64_t value = 0;
            std::cin >> index >> value;
            tree.update(index, value);
        } else if (op == "S") {
            int left = 0;
            int right = 0;
            std::cin >> left >> right;
            std::cout << tree.query_sum(left, right) << '\n';
        } else if (op == "M") {
            int left = 0;
            int right = 0;
            std::cin >> left >> right;
            std::cout << tree.query_min(left, right) << '\n';
        }
    }
    return 0;
}
