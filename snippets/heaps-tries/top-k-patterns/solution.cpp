#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <iostream>
#include <utility>
#include <vector>

static void sift_down(std::vector<std::int64_t>& heap, std::size_t i) {
    while (true) {
        std::size_t smallest = i;
        std::size_t left = 2 * i + 1;
        std::size_t right = 2 * i + 2;
        if (left < heap.size() && heap[left] < heap[smallest]) {
            smallest = left;
        }
        if (right < heap.size() && heap[right] < heap[smallest]) {
            smallest = right;
        }
        if (smallest == i) {
            break;
        }
        std::swap(heap[i], heap[smallest]);
        i = smallest;
    }
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    std::int64_t k_input = 0;
    if (!(std::cin >> n >> k_input)) {
        return 0;
    }
    std::size_t k = k_input > 0 ? static_cast<std::size_t>(k_input) : 0;
    if (k > n) {
        k = n;
    }
    std::vector<std::int64_t> heap;
    heap.reserve(k);
    for (std::size_t i = 0; i < n; ++i) {
        std::int64_t value = 0;
        std::cin >> value;
        if (heap.size() < k) {
            heap.push_back(value);
            std::size_t pos = heap.size() - 1;
            while (pos > 0) {
                std::size_t parent = (pos - 1) / 2;
                if (heap[parent] <= heap[pos]) {
                    break;
                }
                std::swap(heap[parent], heap[pos]);
                pos = parent;
            }
        } else if (k > 0 && value > heap[0]) {
            heap[0] = value;
            sift_down(heap, 0);
        }
    }
    std::sort(heap.begin(), heap.end(), std::greater<std::int64_t>());
    for (std::size_t i = 0; i < heap.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << heap[i];
    }
    std::cout << '\n';
    return 0;
}
