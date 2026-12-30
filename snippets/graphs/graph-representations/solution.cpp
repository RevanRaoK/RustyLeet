#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::size_t m = 0;
    if (!(std::cin >> n >> m)) {
        return 0;
    }
    std::vector<std::vector<int>> adj(n);
    for (std::size_t e = 0; e < m; ++e) {
        int u = 0;
        int v = 0;
        std::cin >> u >> v;
        adj[static_cast<std::size_t>(u)].push_back(v);
        adj[static_cast<std::size_t>(v)].push_back(u);
    }
    for (std::vector<int>& row : adj) {
        std::sort(row.begin(), row.end());
    }
    for (std::size_t i = 0; i < n; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << adj[i].size();
    }
    std::cout << '\n';
    for (std::size_t i = 0; i < n; ++i) {
        std::cout << i << ':';
        for (int neighbor : adj[i]) {
            std::cout << ' ' << neighbor;
        }
        std::cout << '\n';
    }
    return 0;
}
