#include <cstddef>
#include <cstdint>
#include <iostream>
#include <string>
#include <vector>

struct Node {
    std::int64_t value = 0;
    int left = -1;
    int right = -1;
};

class Bst {
public:
    int root = -1;
    std::vector<Node> nodes;

    int find(std::int64_t value) const {
        int cur = root;
        while (cur >= 0) {
            if (value == nodes[static_cast<std::size_t>(cur)].value) {
                return cur;
            }
            cur = value < nodes[static_cast<std::size_t>(cur)].value
                      ? nodes[static_cast<std::size_t>(cur)].left
                      : nodes[static_cast<std::size_t>(cur)].right;
        }
        return -1;
    }

    void insert(std::int64_t value) {
        if (root < 0) {
            root = add_node(value);
            return;
        }
        int cur = root;
        while (true) {
            std::int64_t current = nodes[static_cast<std::size_t>(cur)].value;
            if (value == current) {
                return;
            }
            if (value < current) {
                if (nodes[static_cast<std::size_t>(cur)].left < 0) {
                    int id = add_node(value);
                    nodes[static_cast<std::size_t>(cur)].left = id;
                    return;
                }
                cur = nodes[static_cast<std::size_t>(cur)].left;
            } else {
                if (nodes[static_cast<std::size_t>(cur)].right < 0) {
                    int id = add_node(value);
                    nodes[static_cast<std::size_t>(cur)].right = id;
                    return;
                }
                cur = nodes[static_cast<std::size_t>(cur)].right;
            }
        }
    }

    void erase(std::int64_t value) {
        int parent = -1;
        int cur = root;
        while (cur >= 0 && nodes[static_cast<std::size_t>(cur)].value != value) {
            parent = cur;
            cur = value < nodes[static_cast<std::size_t>(cur)].value
                      ? nodes[static_cast<std::size_t>(cur)].left
                      : nodes[static_cast<std::size_t>(cur)].right;
        }
        if (cur < 0) {
            return;
        }
        if (nodes[static_cast<std::size_t>(cur)].left >= 0 &&
            nodes[static_cast<std::size_t>(cur)].right >= 0) {
            int succ_parent = cur;
            int succ = nodes[static_cast<std::size_t>(cur)].right;
            while (nodes[static_cast<std::size_t>(succ)].left >= 0) {
                succ_parent = succ;
                succ = nodes[static_cast<std::size_t>(succ)].left;
            }
            nodes[static_cast<std::size_t>(cur)].value =
                nodes[static_cast<std::size_t>(succ)].value;
            int replacement = nodes[static_cast<std::size_t>(succ)].right;
            if (succ_parent == cur) {
                nodes[static_cast<std::size_t>(succ_parent)].right = replacement;
            } else {
                nodes[static_cast<std::size_t>(succ_parent)].left = replacement;
            }
            return;
        }
        int child = nodes[static_cast<std::size_t>(cur)].left >= 0
                        ? nodes[static_cast<std::size_t>(cur)].left
                        : nodes[static_cast<std::size_t>(cur)].right;
        if (parent < 0) {
            root = child;
        } else if (nodes[static_cast<std::size_t>(parent)].left == cur) {
            nodes[static_cast<std::size_t>(parent)].left = child;
        } else {
            nodes[static_cast<std::size_t>(parent)].right = child;
        }
    }

    void print_inorder() const {
        if (root < 0) {
            std::cout << "empty\n";
            return;
        }
        std::vector<int> stack;
        int cur = root;
        bool first = true;
        while (cur >= 0 || !stack.empty()) {
            while (cur >= 0) {
                stack.push_back(cur);
                cur = nodes[static_cast<std::size_t>(cur)].left;
            }
            cur = stack.back();
            stack.pop_back();
            if (!first) {
                std::cout << ' ';
            }
            first = false;
            std::cout << nodes[static_cast<std::size_t>(cur)].value;
            cur = nodes[static_cast<std::size_t>(cur)].right;
        }
        std::cout << '\n';
    }

private:
    int add_node(std::int64_t value) {
        Node node;
        node.value = value;
        nodes.push_back(node);
        return static_cast<int>(nodes.size() - 1);
    }
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    Bst tree;
    for (std::size_t i = 0; i < q; ++i) {
        std::string op;
        std::cin >> op;
        if (op == "P") {
            tree.print_inorder();
        } else if (op == "S") {
            std::int64_t x = 0;
            std::cin >> x;
            std::cout << (tree.find(x) >= 0 ? "yes\n" : "no\n");
        } else if (op == "I") {
            std::int64_t x = 0;
            std::cin >> x;
            tree.insert(x);
        } else if (op == "D") {
            std::int64_t x = 0;
            std::cin >> x;
            tree.erase(x);
        }
    }
    return 0;
}
