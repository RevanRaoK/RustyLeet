#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t q = 0;
    if (!(std::cin >> q) || q < 0) {
        return 0;
    }
    const std::size_t capacity = static_cast<std::size_t>(q + 1);
    std::vector<std::int64_t> data(capacity, 0);
    std::size_t head = 0;
    std::size_t length = 0;
    for (std::int64_t step = 0; step < q; ++step) {
        std::string op;
        std::cin >> op;
        if (op == "push_front") {
            std::int64_t value = 0;
            std::cin >> value;
            head = (head + capacity - 1) % capacity;
            data[head] = value;
            ++length;
        } else if (op == "push_back") {
            std::int64_t value = 0;
            std::cin >> value;
            data[(head + length) % capacity] = value;
            ++length;
        } else if (op == "pop_front") {
            if (length == 0) {
                std::cout << "empty\n";
            } else {
                std::int64_t value = data[head];
                head = (head + 1) % capacity;
                --length;
                std::cout << value << '\n';
            }
        } else if (op == "pop_back") {
            if (length == 0) {
                std::cout << "empty\n";
            } else {
                --length;
                std::cout << data[(head + length) % capacity] << '\n';
            }
        } else if (op == "front") {
            if (length == 0) {
                std::cout << "empty\n";
            } else {
                std::cout << data[head] << '\n';
            }
        } else if (op == "back") {
            if (length == 0) {
                std::cout << "empty\n";
            } else {
                std::cout << data[(head + length - 1) % capacity] << '\n';
            }
        } else if (op == "size") {
            std::cout << length << '\n';
        }
    }
    for (std::size_t i = 0; i < length; ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << data[(head + i) % capacity];
    }
    std::cout << '\n';
    return 0;
}
