#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

static constexpr std::int64_t MOD1 = 1000000007;
static constexpr std::int64_t MOD2 = 1000000009;
static constexpr std::int64_t BASE = 131;

static std::int64_t sub_hash(const std::vector<std::int64_t>& h,
                             const std::vector<std::int64_t>& p,
                             std::size_t l, std::size_t r, std::int64_t mod) {
    std::int64_t value = (h[r] - (h[l] * p[r - l]) % mod) % mod;
    if (value < 0) {
        value += mod;
    }
    return value;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::string s;
    if (n > 0) {
        std::cin >> s;
    }
    std::vector<std::int64_t> h1(n + 1, 0), h2(n + 1, 0);
    std::vector<std::int64_t> p1(n + 1, 1), p2(n + 1, 1);
    for (std::size_t i = 0; i < n; ++i) {
        std::int64_t code = s[i] - 'a' + 1;
        h1[i + 1] = (h1[i] * BASE + code) % MOD1;
        h2[i + 1] = (h2[i] * BASE + code) % MOD2;
        p1[i + 1] = (p1[i] * BASE) % MOD1;
        p2[i + 1] = (p2[i] * BASE) % MOD2;
    }
    std::size_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    for (std::size_t k = 0; k < q; ++k) {
        std::size_t l1 = 0, r1 = 0, l2 = 0, r2 = 0;
        std::cin >> l1 >> r1 >> l2 >> r2;
        std::size_t len1 = r1 - l1;
        std::size_t len2 = r2 - l2;
        if (len1 != len2) {
            std::cout << 0 << '\n';
            continue;
        }
        std::int64_t a1 = sub_hash(h1, p1, l1, r1, MOD1);
        std::int64_t b1 = sub_hash(h1, p1, l2, r2, MOD1);
        std::int64_t a2 = sub_hash(h2, p2, l1, r1, MOD2);
        std::int64_t b2 = sub_hash(h2, p2, l2, r2, MOD2);
        bool equal = (a1 == b1 && a2 == b2);
        if (equal) {
            for (std::size_t t = 0; t < len1; ++t) {
                if (s[l1 + t] != s[l2 + t]) {
                    equal = false;
                    break;
                }
            }
        }
        std::cout << (equal ? 1 : 0) << '\n';
    }
    return 0;
}
