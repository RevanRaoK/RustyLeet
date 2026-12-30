#include <cctype>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

static int precedence(char op) {
    if (op == '+' || op == '-') {
        return 1;
    }
    return 2;
}

static bool apply_op(std::vector<std::int64_t>& values, char op) {
    if (values.size() < 2) {
        return false;
    }
    std::int64_t right = values.back();
    values.pop_back();
    std::int64_t left = values.back();
    values.pop_back();
    std::int64_t out = 0;
    if (op == '+') {
        out = left + right;
    } else if (op == '-') {
        out = left - right;
    } else if (op == '*') {
        out = left * right;
    } else if (op == '/') {
        if (right == 0) {
            return false;
        }
        out = left / right;
    } else {
        return false;
    }
    values.push_back(out);
    return true;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::string line;
    std::getline(std::cin, line);
    bool blank = true;
    for (char c : line) {
        if (!std::isspace(static_cast<unsigned char>(c))) {
            blank = false;
            break;
        }
    }
    if (blank) {
        std::cout << "0\n";
        return 0;
    }
    std::vector<std::int64_t> values;
    std::vector<char> ops;
    bool ok = true;
    std::size_t i = 0;
    while (i < line.size() && ok) {
        char c = line[i];
        if (std::isspace(static_cast<unsigned char>(c))) {
            ++i;
        } else if (c >= '0' && c <= '9') {
            std::int64_t number = 0;
            while (i < line.size() && line[i] >= '0' && line[i] <= '9') {
                number = number * 10 + (line[i] - '0');
                ++i;
            }
            values.push_back(number);
        } else if (c == '(') {
            ops.push_back(c);
            ++i;
        } else if (c == ')') {
            while (ok && !ops.empty() && ops.back() != '(') {
                char op = ops.back();
                ops.pop_back();
                if (!apply_op(values, op)) {
                    ok = false;
                }
            }
            if (ok) {
                if (ops.empty() || ops.back() != '(') {
                    ok = false;
                } else {
                    ops.pop_back();
                }
            }
            ++i;
        } else if (c == '+' || c == '-' || c == '*' || c == '/') {
            while (ok && !ops.empty() && ops.back() != '(' &&
                   precedence(ops.back()) >= precedence(c)) {
                char op = ops.back();
                ops.pop_back();
                if (!apply_op(values, op)) {
                    ok = false;
                }
            }
            if (ok) {
                ops.push_back(c);
            }
            ++i;
        } else {
            ok = false;
        }
    }
    while (ok && !ops.empty()) {
        char op = ops.back();
        ops.pop_back();
        if (op == '(' || !apply_op(values, op)) {
            ok = false;
        }
    }
    if (!ok || values.size() != 1) {
        std::cout << "error\n";
        return 0;
    }
    std::cout << values.back() << '\n';
    return 0;
}
