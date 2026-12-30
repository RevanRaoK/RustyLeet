#include <cstdint>
#include <iostream>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    if (n < 0) {
        n = 0;
    }
    std::int64_t capacity = 0;
    std::int64_t size = 0;
    std::int64_t copies = 0;
    for (std::int64_t push = 0; push < n; ++push) {
        if (size == capacity) {
            if (capacity == 0) {
                capacity = 1;
            } else {
                copies += size;
                capacity *= 2;
            }
        }
        ++size;
    }
    std::cout << capacity << ' ' << copies << '\n';
    return 0;
}
