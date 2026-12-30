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

static int child_at(const std::vector<Node>& nodes, int id, std::size_t index) {
    const Node& node = nodes[static_cast<std::size_t>(id)];
    return index == 0 ? node.left : node.right;
}

static void preorder(const std::vector<Node>& nodes, int id, std::vector<std::int64_t>& out) {
    if (id < 0) {
        return;
    }
    out.push_back(nodes[static_cast<std::size_t>(id)].value);
    preorder(nodes, child_at(nodes, id, 0), out);
    preorder(nodes, child_at(nodes, id, 1), out);
}

static void inorder(const std::vector<Node>& nodes, int id, std::vector<std::int64_t>& out) {
    if (id < 0) {
        return;
    }
    inorder(nodes, child_at(nodes, id, 0), out);
    out.push_back(nodes[static_cast<std::size_t>(id)].value);
    inorder(nodes, child_at(nodes, id, 1), out);
}

static void postorder(const std::vector<Node>& nodes, int id, std::vector<std::int64_t>& out) {
    if (id < 0) {
        return;
    }
    postorder(nodes, child_at(nodes, id, 0), out);
    postorder(nodes, child_at(nodes, id, 1), out);
    out.push_back(nodes[static_cast<std::size_t>(id)].value);
}

static void print_line(const std::vector<std::int64_t>& values) {
    for (std::size_t i = 0; i < values.size(); ++i) {
        if (i > 0) {
            std::cout << ' ';
        }
        std::cout << values[i];
    }
    std::cout << '\n';
}

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::vector<Node> nodes;
    int root = read_tree(nodes);
    std::vector<std::int64_t> pre;
    std::vector<std::int64_t> in;
    std::vector<std::int64_t> post;
    std::vector<std::int64_t> level;
    if (root >= 0) {
        preorder(nodes, root, pre);
        inorder(nodes, root, in);
        postorder(nodes, root, post);
        std::vector<int> queue;
        queue.push_back(root);
        for (std::size_t head = 0; head < queue.size(); ++head) {
            int cur = queue[head];
            level.push_back(nodes[static_cast<std::size_t>(cur)].value);
            const Node& node = nodes[static_cast<std::size_t>(cur)];
            if (node.left >= 0) {
                queue.push_back(node.left);
            }
            if (node.right >= 0) {
                queue.push_back(node.right);
            }
        }
    }
    print_line(pre);
    print_line(in);
    print_line(post);
    print_line(level);
    return 0;
}
