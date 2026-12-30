#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <iostream>
#include <queue>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::size_t m = 0;
    if (!(std::cin >> n >> m)) {
        return 0;
    }
    std::vector<std::vector<std::size_t>> adj(n);
    std::vector<std::int64_t> indegree(n, 0);
    for (std::size_t e = 0; e < m; ++e) {
        std::size_t u = 0;
        std::size_t v = 0;
        std::cin >> u >> v;
        adj[u].push_back(v);
        indegree[v] += 1;
    }
    for (std::vector<std::size_t>& row : adj) {
        std::sort(row.begin(), row.end());
    }
    std::priority_queue<std::size_t, std::vector<std::size_t>, std::greater<std::size_t>> ready;
    for (std::size_t i = 0; i < n; ++i) {
        if (indegree[i] == 0) {
            ready.push(i);
        }
    }
    std::vector<std::size_t> order;
    while (!ready.empty()) {
        std::size_t u = ready.top();
        ready.pop();
        order.push_back(u);
        for (std::size_t v : adj[u]) {
            indegree[v] -= 1;
            if (indegree[v] == 0) {
                ready.push(v);
            }
        }
    }
    if (order.size() != n) {
        std::cout << "cycle\n";
        return 0;
    }
    for (std::size_t i = 0; i < order.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << order[i];
    }
    std::cout << '\n';
    return 0;
}
