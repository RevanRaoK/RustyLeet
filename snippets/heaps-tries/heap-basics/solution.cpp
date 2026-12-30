#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <utility>
#include <vector>

class MinHeap {
public:
    std::vector<std::int64_t> data;

    void push(std::int64_t value) {
        data.push_back(value);
        std::size_t i = data.size() - 1;
        while (i > 0) {
            std::size_t parent = (i - 1) / 2;
            if (data[parent] <= data[i]) {
                break;
            }
            std::swap(data[parent], data[i]);
            i = parent;
        }
    }

    bool pop(std::int64_t& out) {
        if (data.empty()) {
            return false;
        }
        out = data[0];
        std::int64_t last = data.back();
        data.pop_back();
        if (!data.empty()) {
            data[0] = last;
            std::size_t i = 0;
            while (true) {
                std::size_t smallest = i;
                std::size_t left = 2 * i + 1;
                std::size_t right = 2 * i + 2;
                if (left < data.size() && data[left] < data[smallest]) {
                    smallest = left;
                }
                if (right < data.size() && data[right] < data[smallest]) {
                    smallest = right;
                }
                if (smallest == i) {
                    break;
                }
                std::swap(data[i], data[smallest]);
                i = smallest;
            }
        }
        return true;
    }

    void print_array() const {
        if (data.empty()) {
            std::cout << "empty\n";
            return;
        }
        for (std::size_t i = 0; i < data.size(); ++i) {
            if (i > 0) {
                std::cout << ' ';
            }
            std::cout << data[i];
        }
        std::cout << '\n';
    }
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    MinHeap heap;
    for (std::size_t i = 0; i < q; ++i) {
        std::string op;
        std::cin >> op;
        if (op == "P") {
            std::int64_t x = 0;
            std::cin >> x;
            heap.push(x);
        } else if (op == "O") {
            std::int64_t value = 0;
            if (heap.pop(value)) {
                std::cout << value << '\n';
            } else {
                std::cout << "empty\n";
            }
        } else if (op == "T") {
            if (heap.data.empty()) {
                std::cout << "empty\n";
            } else {
                std::cout << heap.data[0] << '\n';
            }
        } else if (op == "A") {
            heap.print_array();
        }
    }
    return 0;
}
