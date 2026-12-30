#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    const int64_t INF = INT64_C(4000000000000000000);
    int64_t *cost = malloc((n + 1) * sizeof(*cost));
    int64_t *dp = malloc((n + 1) * sizeof(*dp));
    if (cost == NULL || dp == NULL) {
        free(cost);
        free(dp);
        return 1;
    }
    cost[0] = 0;
    for (size_t i = 1; i <= n; ++i) {
        if (scanf("%" SCNd64, &cost[i]) != 1) {
            free(cost);
            free(dp);
            return 1;
        }
    }
    for (size_t i = 0; i <= n; ++i) {
        dp[i] = INF;
    }
    dp[0] = 0;
    for (size_t i = 1; i <= n; ++i) {
        if (cost[i] == -1) {
            continue;
        }
        int64_t best = dp[i - 1];
        if (i >= 2 && dp[i - 2] < best) {
            best = dp[i - 2];
        }
        if (best != INF) {
            dp[i] = best + cost[i];
        }
    }
    if (dp[n] == INF) {
        printf("IMPOSSIBLE\n");
    } else {
        printf("%" PRId64 "\n", dp[n]);
    }
    free(cost);
    free(dp);
    return 0;
}
