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
    int source = 0;
    if (!(std::cin >> n >> m >> source)) {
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
    std::vector<int> bfs_order;
    std::vector<std::int64_t> dist(n, -1);
    std::vector<char> bfs_seen(n, 0);
    std::vector<int> queue;
    queue.reserve(n);
    queue.push_back(source);
    bfs_seen[static_cast<std::size_t>(source)] = 1;
    dist[static_cast<std::size_t>(source)] = 0;
    std::size_t head = 0;
    while (head < queue.size()) {
        int u = queue[head++];
        bfs_order.push_back(u);
        for (int v : adj[static_cast<std::size_t>(u)]) {
            if (!bfs_seen[static_cast<std::size_t>(v)]) {
                bfs_seen[static_cast<std::size_t>(v)] = 1;
                dist[static_cast<std::size_t>(v)] = dist[static_cast<std::size_t>(u)] + 1;
                queue.push_back(v);
            }
        }
    }
    std::vector<int> dfs_order;
    std::vector<char> dfs_seen(n, 0);
    std::vector<std::size_t> next_idx(n, 0);
    std::vector<int> stack;
    stack.push_back(source);
    dfs_seen[static_cast<std::size_t>(source)] = 1;
    dfs_order.push_back(source);
    while (!stack.empty()) {
        int u = stack.back();
        std::size_t& idx = next_idx[static_cast<std::size_t>(u)];
        const std::vector<int>& row = adj[static_cast<std::size_t>(u)];
        while (idx < row.size() && dfs_seen[static_cast<std::size_t>(row[idx])]) {
            ++idx;
        }
        if (idx < row.size()) {
            int v = row[idx];
            ++idx;
            dfs_seen[static_cast<std::size_t>(v)] = 1;
            stack.push_back(v);
            dfs_order.push_back(v);
        } else {
            stack.pop_back();
        }
    }
    std::cout << "bfs:";
    for (int v : bfs_order) {
        std::cout << ' ' << v;
    }
    std::cout << '\n';
    std::cout << "dfs:";
    for (int v : dfs_order) {
        std::cout << ' ' << v;
    }
    std::cout << '\n';
    std::cout << "dist:";
    for (std::size_t i = 0; i < n; ++i) {
        std::cout << ' ' << dist[i];
    }
    std::cout << '\n';
    return 0;
}
