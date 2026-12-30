#include <array>
#include <cstddef>
#include <iostream>
#include <string>
#include <vector>

struct Node {
    std::array<int, 26> next;
    bool terminal = false;
    int subtree = 0;

    Node() {
        next.fill(-1);
    }
};

class Trie {
public:
    std::vector<Node> nodes;

    Trie() {
        nodes.emplace_back();
    }

    void insert(const std::string& word) {
        std::vector<int> path;
        int cur = 0;
        path.push_back(cur);
        for (char ch : word) {
            int c = ch - 'a';
            if (nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)] < 0) {
                int id = static_cast<int>(nodes.size());
                nodes.emplace_back();
                nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)] = id;
            }
            cur = nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)];
            path.push_back(cur);
        }
        if (nodes[static_cast<std::size_t>(cur)].terminal) {
            return;
        }
        nodes[static_cast<std::size_t>(cur)].terminal = true;
        for (int id : path) {
            nodes[static_cast<std::size_t>(id)].subtree += 1;
        }
    }

    bool contains(const std::string& word) const {
        int cur = 0;
        for (char ch : word) {
            int c = ch - 'a';
            int nxt = nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)];
            if (nxt < 0) {
                return false;
            }
            cur = nxt;
        }
        return nodes[static_cast<std::size_t>(cur)].terminal;
    }

    int count_prefix(const std::string& prefix) const {
        int cur = 0;
        for (char ch : prefix) {
            int c = ch - 'a';
            int nxt = nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)];
            if (nxt < 0) {
                return 0;
            }
            cur = nxt;
        }
        return nodes[static_cast<std::size_t>(cur)].subtree;
    }
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::size_t q = 0;
    if (!(std::cin >> q)) {
        return 0;
    }
    Trie trie;
    for (std::size_t i = 0; i < q; ++i) {
        std::string op;
        std::cin >> op;
        if (op == "I") {
            std::string word;
            std::cin >> word;
            trie.insert(word);
        } else if (op == "Q") {
            std::string word;
            std::cin >> word;
            std::cout << (trie.contains(word) ? "yes\n" : "no\n");
        } else if (op == "C") {
            std::string prefix;
            std::cin >> prefix;
            std::cout << trie.count_prefix(prefix) << '\n';
        }
    }
    return 0;
}
