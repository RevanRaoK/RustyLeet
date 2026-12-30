#include <cstdint>
#include <iostream>

static std::int64_t floor_log2(std::int64_t n) {
    std::int64_t lg = 0;
    while (n > 1) {
        n >>= 1;
        ++lg;
    }
    return lg;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::int64_t lg = floor_log2(n);
    std::int64_t linear = n;
    std::int64_t nlogn = n * lg;
    std::int64_t quadratic = n * n;
    std::cout << lg << ' ' << linear << ' ' << nlogn << ' ' << quadratic
              << '\n';
    return 0;
}
