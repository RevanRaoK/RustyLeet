#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

static int64_t memo[93];

static int64_t fib(int n) {
    if (n <= 1) {
        return (int64_t)n;
    }
    if (memo[n] != -1) {
        return memo[n];
    }
    int64_t value = fib(n - 1) + fib(n - 2);
    memo[n] = value;
    return value;
}

int main(void) {
    int n = 0;
    if (scanf("%d", &n) != 1 || n < 0 || n > 92) {
        return 1;
    }
    for (int i = 0; i < 93; ++i) {
        memo[i] = -1;
    }
    printf("%" PRId64 "\n", fib(n));
    return 0;
}
