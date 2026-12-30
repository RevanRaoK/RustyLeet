#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

static bool dfs(const int *grid, int rows, int cols, int r, int c, char *visited,
                int *path_r, int *path_c, int *path_len) {
    if (r == rows - 1 && c == cols - 1) {
        return true;
    }
    static const int dr[4] = {0, 1, 0, -1};
    static const int dc[4] = {1, 0, -1, 0};
    for (int d = 0; d < 4; ++d) {
        int nr = r + dr[d];
        int nc = c + dc[d];
        if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
            continue;
        }
        size_t idx = (size_t)nr * (size_t)cols + (size_t)nc;
        if (grid[idx] != 0 || visited[idx]) {
            continue;
        }
        visited[idx] = 1;
        int depth = *path_len;
        path_r[depth] = nr;
        path_c[depth] = nc;
        *path_len = depth + 1;
        if (dfs(grid, rows, cols, nr, nc, visited, path_r, path_c, path_len)) {
            return true;
        }
        *path_len = depth;
        visited[idx] = 0;
    }
    return false;
}

int main(void) {
    int rows = 0;
    int cols = 0;
    if (scanf("%d %d", &rows, &cols) != 2) {
        return 1;
    }
    if (rows <= 0 || cols <= 0) {
        printf("no path\n");
        return 0;
    }
    size_t total = (size_t)rows * (size_t)cols;
    int *grid = malloc(total * sizeof(*grid));
    char *visited = calloc(total, sizeof(*visited));
    int *path_r = malloc(total * sizeof(*path_r));
    int *path_c = malloc(total * sizeof(*path_c));
    if (grid == NULL || visited == NULL || path_r == NULL || path_c == NULL) {
        free(grid);
        free(visited);
        free(path_r);
        free(path_c);
        return 1;
    }
    for (size_t i = 0; i < total; ++i) {
        if (scanf("%d", &grid[i]) != 1) {
            free(grid);
            free(visited);
            free(path_r);
            free(path_c);
            return 1;
        }
    }
    if (grid[0] != 0 || grid[total - 1] != 0) {
        printf("no path\n");
        free(grid);
        free(visited);
        free(path_r);
        free(path_c);
        return 0;
    }
    visited[0] = 1;
    path_r[0] = 0;
    path_c[0] = 0;
    int path_len = 1;
    if (!dfs(grid, rows, cols, 0, 0, visited, path_r, path_c, &path_len)) {
        printf("no path\n");
    } else {
        for (int i = 0; i < path_len; ++i) {
            if (i > 0) {
                putchar(' ');
            }
            printf("(%d,%d)", path_r[i], path_c[i]);
        }
        putchar('\n');
    }
    free(grid);
    free(visited);
    free(path_r);
    free(path_c);
    return 0;
}
