#include <cstdint>
#include <iostream>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t rows = 0;
    std::int64_t cols = 0;
    std::int64_t line_size = 1;
    if (!(std::cin >> rows >> cols >> line_size)) {
        return 0;
    }
    if (line_size < 1) {
        line_size = 1;
    }
    std::int64_t total = rows * cols;
    std::int64_t row_misses = 0;
    std::int64_t previous = -1;
    for (std::int64_t address = 0; address < total; ++address) {
        std::int64_t line = address / line_size;
        if (line != previous) {
            ++row_misses;
            previous = line;
        }
    }
    std::int64_t col_misses = 0;
    previous = -1;
    for (std::int64_t col = 0; col < cols; ++col) {
        for (std::int64_t row = 0; row < rows; ++row) {
            std::int64_t address = row * cols + col;
            std::int64_t line = address / line_size;
            if (line != previous) {
                ++col_misses;
                previous = line;
            }
        }
    }
    std::cout << row_misses << ' ' << col_misses << '\n';
    return 0;
}
