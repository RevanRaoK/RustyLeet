#include <array>
#include <cstddef>
#include <iostream>
#include <string>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::string s;
    if (n > 0) {
        std::cin >> s;
    }
    std::array<int, 26> counts{};
    for (char ch : s) {
        ++counts[static_cast<std::size_t>(ch - 'a')];
    }
    for (char ch : s) {
        if (counts[static_cast<std::size_t>(ch - 'a')] == 1) {
            std::cout << ch << '\n';
            return 0;
        }
    }
    std::cout << "-1\n";
    return 0;
}
