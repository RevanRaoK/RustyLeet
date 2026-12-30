#include <cstddef>
#include <iostream>
#include <utility>
#include <vector>

static bool dfs(const std::vector<std::vector<int>>& grid, int rows, int cols,
                int r, int c, std::vector<std::vector<char>>& visited,
                std::vector<std::pair<int, int>>& path) {
    if (r == rows - 1 && c == cols - 1) {
        return true;
    }
    const int dr[4] = {0, 1, 0, -1};
    const int dc[4] = {1, 0, -1, 0};
    for (int d = 0; d < 4; ++d) {
        int nr = r + dr[d];
        int nc = c + dc[d];
        if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
            continue;
        }
        if (grid[nr][nc] != 0 || visited[nr][nc]) {
            continue;
        }
        visited[nr][nc] = 1;
        path.push_back({nr, nc});
        if (dfs(grid, rows, cols, nr, nc, visited, path)) {
            return true;
        }
        path.pop_back();
        visited[nr][nc] = 0;
    }
    return false;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int rows = 0;
    int cols = 0;
    if (!(std::cin >> rows >> cols)) {
        return 0;
    }
    if (rows <= 0 || cols <= 0) {
        std::cout << "no path\n";
        return 0;
    }
    std::vector<std::vector<int>> grid(rows, std::vector<int>(cols, 0));
    for (int r = 0; r < rows; ++r) {
        for (int c = 0; c < cols; ++c) {
            if (!(std::cin >> grid[r][c])) {
                return 0;
            }
        }
    }
    if (grid[0][0] != 0 || grid[rows - 1][cols - 1] != 0) {
        std::cout << "no path\n";
        return 0;
    }
    std::vector<std::vector<char>> visited(rows, std::vector<char>(cols, 0));
    std::vector<std::pair<int, int>> path;
    visited[0][0] = 1;
    path.push_back({0, 0});
    if (!dfs(grid, rows, cols, 0, 0, visited, path)) {
        std::cout << "no path\n";
        return 0;
    }
    for (std::size_t i = 0; i < path.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << '(' << path[i].first << ',' << path[i].second << ')';
    }
    std::cout << '\n';
    return 0;
}
