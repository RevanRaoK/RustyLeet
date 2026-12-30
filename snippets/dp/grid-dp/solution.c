#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t rows = 0;
    size_t cols = 0;
    if (scanf("%zu %zu", &rows, &cols) != 2) {
        return 1;
    }
    if (rows == 0 || cols == 0) {
        printf("IMPOSSIBLE\n");
        return 0;
    }
    const int64_t INF = INT64_C(4000000000000000000);
    size_t total = rows * cols;
    int64_t *grid = malloc(total * sizeof(*grid));
    int64_t *dp = malloc(total * sizeof(*dp));
    if (grid == NULL || dp == NULL) {
        free(grid);
        free(dp);
        return 1;
    }
    for (size_t i = 0; i < rows; ++i) {
        for (size_t j = 0; j < cols; ++j) {
            if (scanf("%" SCNd64, &grid[i * cols + j]) != 1) {
                free(grid);
                free(dp);
                return 1;
            }
        }
    }
    for (size_t k = 0; k < total; ++k) {
        dp[k] = INF;
    }
    for (size_t i = 0; i < rows; ++i) {
        for (size_t j = 0; j < cols; ++j) {
            size_t k = i * cols + j;
            if (grid[k] == -1) {
                continue;
            }
            if (i == 0 && j == 0) {
                dp[k] = grid[k];
                continue;
            }
            int64_t best = INF;
            if (i > 0) {
                best = dp[(i - 1) * cols + j];
            }
            if (j > 0 && dp[i * cols + (j - 1)] < best) {
                best = dp[i * cols + (j - 1)];
            }
            if (best != INF) {
                dp[k] = best + grid[k];
            }
        }
    }
    if (dp[total - 1] == INF) {
        printf("IMPOSSIBLE\n");
    } else {
        printf("%" PRId64 "\n", dp[total - 1]);
    }
    free(grid);
    free(dp);
    return 0;
}
