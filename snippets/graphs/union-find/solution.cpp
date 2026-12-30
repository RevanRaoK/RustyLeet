#include <cstddef>
#include <cstdint>
#include <iostream>
#include <utility>
#include <vector>

class DisjointSet {
public:
    explicit DisjointSet(std::size_t n) : parent_(n), size_(n, 1), components_(n) {
        for (std::size_t i = 0; i < n; ++i) {
            parent_[i] = i;
        }
    }

    std::size_t find(std::size_t x) {
        std::size_t root = x;
        while (parent_[root] != root) {
            root = parent_[root];
        }
        while (parent_[x] != x) {
            std::size_t next = parent_[x];
            parent_[x] = root;
            x = next;
        }
        return root;
    }

    void unite(std::size_t a, std::size_t b) {
        std::size_t ra = find(a);
        std::size_t rb = find(b);
        if (ra == rb) {
            return;
        }
        if (size_[ra] < size_[rb] || (size_[ra] == size_[rb] && ra > rb)) {
            std::swap(ra, rb);
        }
        parent_[rb] = ra;
        size_[ra] += size_[rb];
        components_ -= 1;
    }

    std::size_t components() const {
        return components_;
    }

private:
    std::vector<std::size_t> parent_;
    std::vector<std::size_t> size_;
    std::size_t components_;
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::size_t m = 0;
    if (!(std::cin >> n >> m)) {
        return 0;
    }
    DisjointSet dsu(n);
    for (std::size_t e = 0; e < m; ++e) {
        std::size_t u = 0;
        std::size_t v = 0;
        std::cin >> u >> v;
        dsu.unite(u, v);
    }
    std::cout << "components: " << dsu.components() << '\n';
    std::cout << "roots:";
    for (std::size_t i = 0; i < n; ++i) {
        std::cout << ' ' << dsu.find(i);
    }
    std::cout << '\n';
    return 0;
}
