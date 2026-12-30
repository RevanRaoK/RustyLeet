#include <cstdint>
#include <iostream>

static std::int64_t gcd(std::int64_t a, std::int64_t b) {
    if (b == 0) {
        return a;
    }
    return gcd(b, a % b);
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t a = 0;
    std::int64_t b = 0;
    if (!(std::cin >> a >> b)) {
        return 0;
    }
    if (a < 0) {
        a = -a;
    }
    if (b < 0) {
        b = -b;
    }
    std::int64_t g = gcd(a, b);
    std::int64_t l = (g == 0) ? 0 : (a / g) * b;
    std::cout << g << ' ' << l << '\n';
    return 0;
}
