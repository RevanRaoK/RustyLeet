#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int popcount_size(size_t mask) {
    int count = 0;
    while (mask != 0) {
        count += (int)(mask & (size_t)1u);
        mask >>= 1;
    }
    return count;
}

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1 || n > 8) {
        return 1;
    }
    size_t total = (size_t)1u << n;
    int64_t *cost = NULL;
    if (n > 0) {
        cost = malloc(n * n * sizeof(*cost));
        if (cost == NULL) {
            return 1;
        }
        for (size_t i = 0; i < n * n; ++i) {
            if (scanf("%" SCNd64, &cost[i]) != 1) {
                free(cost);
                return 1;
            }
        }
    }
    const int64_t INF = INT64_C(4000000000000000000);
    int64_t *dp = malloc(total * sizeof(*dp));
    if (dp == NULL) {
        free(cost);
        return 1;
    }
    for (size_t mask = 0; mask < total; ++mask) {
        dp[mask] = INF;
    }
    dp[0] = 0;
    for (size_t mask = 0; mask < total; ++mask) {
        if (dp[mask] == INF) {
            continue;
        }
        int slot = popcount_size(mask);
        if ((size_t)slot >= n) {
            continue;
        }
        for (size_t job = 0; job < n; ++job) {
            if ((mask & ((size_t)1u << job)) != 0) {
                continue;
            }
            int64_t c = cost[job * n + (size_t)slot];
            if (c < 0) {
                continue;
            }
            size_t next = mask | ((size_t)1u << job);
            int64_t candidate = dp[mask] + c;
            if (candidate < dp[next]) {
                dp[next] = candidate;
            }
        }
    }
    if (dp[total - 1] == INF) {
        printf("IMPOSSIBLE\n");
    } else {
        printf("%" PRId64 "\n", dp[total - 1]);
    }
    free(cost);
    free(dp);
    return 0;
}
