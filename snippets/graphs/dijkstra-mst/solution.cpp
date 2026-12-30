#include <algorithm>
#include <cstdint>
#include <functional>
#include <iostream>
#include <limits>
#include <queue>
#include <utility>
#include <vector>

struct Edge {
    int u;
    int v;
    std::int64_t weight;
    int index;
};

class DisjointSet {
public:
    explicit DisjointSet(int n) : parent_(static_cast<std::size_t>(n)),
                                  size_(static_cast<std::size_t>(n), 1) {
        for (int i = 0; i < n; ++i) {
            parent_[static_cast<std::size_t>(i)] = static_cast<std::size_t>(i);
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

    bool unite(std::size_t a, std::size_t b) {
        std::size_t ra = find(a);
        std::size_t rb = find(b);
        if (ra == rb) {
            return false;
        }
        if (size_[ra] < size_[rb] || (size_[ra] == size_[rb] && ra > rb)) {
            std::swap(ra, rb);
        }
        parent_[rb] = ra;
        size_[ra] += size_[rb];
        return true;
    }

private:
    std::vector<std::size_t> parent_;
    std::vector<std::size_t> size_;
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n = 0;
    int m = 0;
    int source = 0;
    if (!(std::cin >> n >> m >> source)) {
        return 0;
    }
    std::vector<std::vector<std::pair<int, std::int64_t>>> adj(static_cast<std::size_t>(n));
    std::vector<Edge> edges;
    edges.reserve(static_cast<std::size_t>(m));
    for (int e = 0; e < m; ++e) {
        int u = 0;
        int v = 0;
        std::int64_t w = 0;
        std::cin >> u >> v >> w;
        adj[static_cast<std::size_t>(u)].push_back({v, w});
        adj[static_cast<std::size_t>(v)].push_back({u, w});
        edges.push_back({u, v, w, e});
    }
    for (auto& row : adj) {
        std::sort(row.begin(), row.end());
    }
    const std::int64_t INF = std::numeric_limits<std::int64_t>::max() / 4;
    std::vector<std::int64_t> dist(static_cast<std::size_t>(n), INF);
    using State = std::pair<std::int64_t, int>;
    std::priority_queue<State, std::vector<State>, std::greater<State>> pq;
    dist[static_cast<std::size_t>(source)] = 0;
    pq.push({0, source});
    while (!pq.empty()) {
        State top = pq.top();
        pq.pop();
        std::int64_t d = top.first;
        int u = top.second;
        if (d != dist[static_cast<std::size_t>(u)]) {
            continue;
        }
        for (const auto& entry : adj[static_cast<std::size_t>(u)]) {
            int v = entry.first;
            std::int64_t w = entry.second;
            std::int64_t nd = d + w;
            if (nd < dist[static_cast<std::size_t>(v)]) {
                dist[static_cast<std::size_t>(v)] = nd;
                pq.push({nd, v});
            }
        }
    }
    std::sort(edges.begin(), edges.end(), [](const Edge& a, const Edge& b) {
        if (a.weight != b.weight) {
            return a.weight < b.weight;
        }
        int au = std::min(a.u, a.v);
        int av = std::max(a.u, a.v);
        int bu = std::min(b.u, b.v);
        int bv = std::max(b.u, b.v);
        if (au != bu) {
            return au < bu;
        }
        if (av != bv) {
            return av < bv;
        }
        return a.index < b.index;
    });
    DisjointSet dsu(n);
    std::int64_t mst_cost = 0;
    int used = 0;
    for (const Edge& edge : edges) {
        if (dsu.unite(static_cast<std::size_t>(edge.u), static_cast<std::size_t>(edge.v))) {
            mst_cost += edge.weight;
            ++used;
            if (used == n - 1) {
                break;
            }
        }
    }
    bool connected = (n <= 1) || (used == n - 1);
    std::cout << "dist:";
    for (int i = 0; i < n; ++i) {
        std::int64_t value = dist[static_cast<std::size_t>(i)];
        std::cout << ' ' << (value == INF ? -1 : value);
    }
    std::cout << '\n';
    if (connected) {
        std::cout << "mst: " << mst_cost << '\n';
    } else {
        std::cout << "mst: disconnected\n";
    }
    return 0;
}
