#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    int64_t rows = 0;
    int64_t cols = 0;
    int64_t line_size = 1;
    if (scanf("%" SCNd64 " %" SCNd64 " %" SCNd64, &rows, &cols, &line_size) != 3) {
        return 1;
    }
    if (line_size < 1) {
        line_size = 1;
    }
    int64_t total = rows * cols;
    int64_t row_misses = 0;
    int64_t previous = -1;
    for (int64_t address = 0; address < total; ++address) {
        int64_t line = address / line_size;
        if (line != previous) {
            ++row_misses;
            previous = line;
        }
    }
    int64_t col_misses = 0;
    previous = -1;
    for (int64_t col = 0; col < cols; ++col) {
        for (int64_t row = 0; row < rows; ++row) {
            int64_t address = row * cols + col;
            int64_t line = address / line_size;
            if (line != previous) {
                ++col_misses;
                previous = line;
            }
        }
    }
    printf("%" PRId64 " %" PRId64 "\n", row_misses, col_misses);
    return 0;
}
