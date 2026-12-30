#include <cstddef>
#include <cstdint>
#include <iostream>
#include <vector>

struct Node {
    std::int64_t value = 0;
    Node* next = nullptr;
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n) || n < 0) {
        return 0;
    }
    std::vector<Node> nodes(static_cast<std::size_t>(n));
    for (std::int64_t i = 0; i < n; ++i) {
        std::cin >> nodes[static_cast<std::size_t>(i)].value;
        if (i > 0) {
            nodes[static_cast<std::size_t>(i - 1)].next =
                &nodes[static_cast<std::size_t>(i)];
        }
    }
    std::int64_t pos = 0;
    if (!(std::cin >> pos)) {
        return 0;
    }
    if (n > 0 && pos >= 0 && pos < n) {
        nodes.back().next = &nodes[static_cast<std::size_t>(pos)];
    }
    Node* head = n > 0 ? &nodes[0] : nullptr;
    Node* slow = head;
    Node* fast = head;
    bool found = false;
    while (fast != nullptr && fast->next != nullptr) {
        slow = slow->next;
        fast = fast->next->next;
        if (slow == fast) {
            found = true;
            break;
        }
    }
    if (!found) {
        std::cout << "no cycle\n";
        return 0;
    }
    slow = head;
    while (slow != fast) {
        slow = slow->next;
        fast = fast->next;
    }
    std::int64_t entry = 0;
    for (Node* p = head; p != slow; p = p->next) {
        ++entry;
    }
    std::cout << "cycle at " << entry << '\n';
    return 0;
}
