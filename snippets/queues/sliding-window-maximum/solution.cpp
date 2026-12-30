#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n) || n < 0) {
        return 0;
    }
    std::vector<std::int64_t> values(static_cast<std::size_t>(n));
    for (std::int64_t i = 0; i < n; ++i) {
        std::cin >> values[static_cast<std::size_t>(i)];
    }
    std::int64_t k = 0;
    if (!(std::cin >> k)) {
        return 0;
    }
    std::vector<std::int64_t> maxima;
    std::size_t count = static_cast<std::size_t>(n);
    if (k > 0 && static_cast<std::size_t>(k) <= count) {
        std::size_t window = static_cast<std::size_t>(k);
        std::vector<std::size_t> deque(count);
        std::size_t head = 0;
        std::size_t tail = 0;
        for (std::size_t i = 0; i < count; ++i) {
            while (tail > head && i - deque[head] >= window) {
                ++head;
            }
            while (tail > head && values[deque[tail - 1]] <= values[i]) {
                --tail;
            }
            deque[tail++] = i;
            if (i + 1 >= window) {
                maxima.push_back(values[deque[head]]);
            }
        }
    }
    for (std::size_t i = 0; i < maxima.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << maxima[i];
    }
    std::cout << '\n';
    return 0;
}
