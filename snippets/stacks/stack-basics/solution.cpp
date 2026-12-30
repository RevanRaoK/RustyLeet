#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    std::vector<std::int64_t> stack;
    if (q > 0) {
        stack.reserve(static_cast<std::size_t>(q));
    }
    for (std::int64_t step = 0; step < q; ++step) {
        std::string op;
        std::cin >> op;
        if (op == "push") {
            std::int64_t value = 0;
            std::cin >> value;
            stack.push_back(value);
        } else if (op == "pop") {
            if (stack.empty()) {
                std::cout << "empty\n";
            } else {
                std::int64_t value = stack.back();
                stack.pop_back();
                std::cout << value << '\n';
            }
        } else if (op == "top") {
            if (stack.empty()) {
                std::cout << "empty\n";
            } else {
                std::cout << stack.back() << '\n';
            }
        } else if (op == "size") {
            std::cout << stack.size() << '\n';
        }
    }
    for (std::size_t i = 0; i < stack.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << stack[i];
    }
    std::cout << '\n';
    return 0;
}
