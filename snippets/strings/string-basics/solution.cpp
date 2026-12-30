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
    std::string encoded;
    std::size_t i = 0;
    while (i < s.size()) {
        std::size_t j = i + 1;
        while (j < s.size() && s[j] == s[i]) {
            ++j;
        }
        encoded.push_back(s[i]);
        encoded += std::to_string(j - i);
        i = j;
    }
    std::cout << encoded << '\n';
    return 0;
}
