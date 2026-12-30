#include <cstdint>
#include <iostream>
#include <memory>
#include <vector>

struct Node {
    std::int64_t value;
    Node* next;
};

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::int64_t n = 0;
    if (!(std::cin >> n)) {
        return 0;
    }
    std::vector<std::unique_ptr<Node>> pool;
    Node* head = nullptr;
    Node* tail = nullptr;
    for (std::int64_t i = 0; i < n; ++i) {
        std::int64_t value = 0;
        std::cin >> value;
        auto owned = std::make_unique<Node>(Node{value, nullptr});
        Node* node = owned.get();
        pool.push_back(std::move(owned));
        if (head == nullptr) {
            head = node;
        } else {
            tail->next = node;
        }
        tail = node;
    }
    std::int64_t k = 0;
    if (!(std::cin >> k)) {
        return 0;
    }
    if (k > 1) {
        std::int64_t length = 0;
        for (Node* scan = head; scan != nullptr; scan = scan->next) {
            ++length;
        }
        Node dummy{0, head};
        Node* group_prev = &dummy;
        std::int64_t remaining = length;
        while (remaining >= k) {
            Node* first = group_prev->next;
            Node* prev = nullptr;
            Node* curr = first;
            for (std::int64_t count = 0; count < k; ++count) {
                Node* next = curr->next;
                curr->next = prev;
                prev = curr;
                curr = next;
            }
            group_prev->next = prev;
            first->next = curr;
            group_prev = first;
            remaining -= k;
        }
        head = dummy.next;
    }
    for (Node* curr = head; curr != nullptr; curr = curr->next) {
        if (curr != head) {
            std::cout << ' ';
        }
        std::cout << curr->value;
    }
    std::cout << '\n';
    return 0;
}
