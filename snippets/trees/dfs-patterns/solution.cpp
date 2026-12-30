#include <algorithm>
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

struct Stats {
    std::int64_t sum = 0;
    std::int64_t count = 0;
    int height = -1;
    int diameter = 0;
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

static Stats dfs(const std::vector<Node>& nodes, int id) {
    Stats result;
    if (id < 0) {
        return result;
    }
    const Node& node = nodes[static_cast<std::size_t>(id)];
    Stats left = dfs(nodes, node.left);
    Stats right = dfs(nodes, node.right);
    result.sum = node.value + left.sum + right.sum;
    result.count = 1 + left.count + right.count;
    int left_arm = left.count > 0 ? left.height + 1 : 0;
    int right_arm = right.count > 0 ? right.height + 1 : 0;
    result.height = std::max(left_arm, right_arm);
    result.diameter = std::max(left.diameter, right.diameter);
    result.diameter = std::max(result.diameter, left_arm + right_arm);
    return result;
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::vector<Node> nodes;
    int root = read_tree(nodes);
    Stats stats;
    if (root >= 0) {
        stats = dfs(nodes, root);
    }
    std::cout << "max_depth=" << (stats.count > 0 ? stats.height + 1 : 0)
              << " nodes=" << stats.count
              << " sum=" << stats.sum
              << " diameter=" << stats.diameter << '\n';
    return 0;
}
