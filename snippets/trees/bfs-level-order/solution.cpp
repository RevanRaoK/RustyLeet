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

static int read_tree(std::vector<Node>& nodes) {
    std::size_t slots = 0;
    if (!(std::cin >> slots)) {
        return -1;
    }
    nodes.clear();
    std::vector<int> slot_of(slots, -1);
    for (std::size_t i = 0; i < slots; ++i) {
        std::string token;
        if (!(std::cin >> token)) {
            return -1;
        }
        if (token == "null") {
            continue;
        }
        if (i > 0 && slot_of[(i - 1) / 2] == -1) {
            continue;
        }
        int id = static_cast<int>(nodes.size());
        Node node;
        node.value = std::stoll(token);
        nodes.push_back(node);
        slot_of[i] = id;
        if (i > 0) {
            int parent = slot_of[(i - 1) / 2];
            if (i % 2 == 1) {
                nodes[parent].left = id;
            } else {
                nodes[parent].right = id;
            }
        }
    }
    return nodes.empty() ? -1 : 0;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::vector<Node> nodes;
    int root = read_tree(nodes);
    std::vector<std::vector<std::int64_t>> levels;
    if (root >= 0) {
        std::vector<int> queue;
        queue.push_back(root);
        std::size_t head = 0;
        while (head < queue.size()) {
            std::size_t width = queue.size() - head;
            std::vector<std::int64_t> level;
            for (std::size_t k = 0; k < width; ++k) {
                int cur = queue[head++];
                level.push_back(nodes[static_cast<std::size_t>(cur)].value);
                if (nodes[static_cast<std::size_t>(cur)].left >= 0) {
                    queue.push_back(nodes[static_cast<std::size_t>(cur)].left);
                }
                if (nodes[static_cast<std::size_t>(cur)].right >= 0) {
                    queue.push_back(nodes[static_cast<std::size_t>(cur)].right);
                }
            }
            levels.push_back(level);
        }
    }
    std::cout << "levels=" << levels.size() << '\n';
    for (std::size_t d = 0; d < levels.size(); ++d) {
        std::cout << "level " << d << ":";
        for (std::int64_t value : levels[d]) {
            std::cout << ' ' << value;
        }
        std::cout << '\n';
    }
    return 0;
}
