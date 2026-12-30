#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static const int64_t MOD1 = 1000000007;
static const int64_t MOD2 = 1000000009;
static const int64_t BASE = 131;

static int64_t sub_hash(const int64_t *h, const int64_t *p, size_t l,
                        size_t r, int64_t mod) {
    int64_t value = (h[r] - (h[l] * p[r - l]) % mod) % mod;
    if (value < 0) {
        value += mod;
    }
    return value;
}

int main(void) {
    size_t n = 0;
    if (scanf("%zu", &n) != 1) {
        return 1;
    }
    char *s = NULL;
    if (n > 0) {
        s = malloc(n + 1);
        if (s == NULL) {
            return 1;
        }
        if (scanf("%s", s) != 1) {
            free(s);
            return 1;
        }
    }
    int64_t *h1 = malloc((n + 1) * sizeof(*h1));
    int64_t *h2 = malloc((n + 1) * sizeof(*h2));
    int64_t *p1 = malloc((n + 1) * sizeof(*p1));
    int64_t *p2 = malloc((n + 1) * sizeof(*p2));
    if (h1 == NULL || h2 == NULL || p1 == NULL || p2 == NULL) {
        free(h1);
        free(h2);
        free(p1);
        free(p2);
        free(s);
        return 1;
    }
    h1[0] = 0;
    h2[0] = 0;
    p1[0] = 1;
    p2[0] = 1;
    for (size_t i = 0; i < n; ++i) {
        int64_t code = s[i] - 'a' + 1;
        h1[i + 1] = (h1[i] * BASE + code) % MOD1;
        h2[i + 1] = (h2[i] * BASE + code) % MOD2;
        p1[i + 1] = (p1[i] * BASE) % MOD1;
        p2[i + 1] = (p2[i] * BASE) % MOD2;
    }
    size_t q = 0;
    if (scanf("%zu", &q) != 1) {
        free(h1);
        free(h2);
        free(p1);
        free(p2);
        free(s);
        return 1;
    }
    for (size_t k = 0; k < q; ++k) {
        size_t l1 = 0, r1 = 0, l2 = 0, r2 = 0;
        if (scanf("%zu %zu %zu %zu", &l1, &r1, &l2, &r2) != 4) {
            free(h1);
            free(h2);
            free(p1);
            free(p2);
            free(s);
            return 1;
        }
        size_t len1 = r1 - l1;
        size_t len2 = r2 - l2;
        int out = 0;
        if (len1 == len2) {
            int64_t a1 = sub_hash(h1, p1, l1, r1, MOD1);
            int64_t b1 = sub_hash(h1, p1, l2, r2, MOD1);
            int64_t a2 = sub_hash(h2, p2, l1, r1, MOD2);
            int64_t b2 = sub_hash(h2, p2, l2, r2, MOD2);
            if (a1 == b1 && a2 == b2) {
                out = 1;
                for (size_t t = 0; t < len1; ++t) {
                    if (s[l1 + t] != s[l2 + t]) {
                        out = 0;
                        break;
                    }
                }
            }
        }
        printf("%d\n", out);
    }
    free(h1);
    free(h2);
    free(p1);
    free(p2);
    free(s);
    return 0;
}
