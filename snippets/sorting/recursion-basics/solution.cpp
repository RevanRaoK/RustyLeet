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
    if (a < 0 || b < 0) {
        return 1;
    }
    std::cout << gcd(a, b) << '\n';
    return 0;
}
