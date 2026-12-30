#include <cstdint>
#include <iostream>
#include <memory>
#include <string>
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
    auto make_node = [&](std::int64_t value, Node* next) -> Node* {
        auto owned = std::make_unique<Node>(Node{value, next});
        Node* raw = owned.get();
        pool.push_back(std::move(owned));
        return raw;
    };
    for (std::int64_t i = 0; i < n; ++i) {
        std::int64_t value = 0;
        std::cin >> value;
        Node* node = make_node(value, nullptr);
        if (head == nullptr) {
            head = node;
        } else {
            tail->next = node;
        }
        tail = node;
    }
    std::int64_t q = 0;
    std::cin >> q;
    for (std::int64_t step = 0; step < q; ++step) {
        std::string op;
        std::cin >> op;
        if (op == "d") {
            std::int64_t value = 0;
            std::cin >> value;
            Node* prev = nullptr;
            Node* curr = head;
            while (curr != nullptr && curr->value != value) {
                prev = curr;
                curr = curr->next;
            }
            if (curr != nullptr) {
                if (prev == nullptr) {
                    head = curr->next;
                } else {
                    prev->next = curr->next;
                }
            }
        } else if (op == "i") {
            std::int64_t pos = 0;
            std::int64_t value = 0;
            std::cin >> pos >> value;
            Node* prev = nullptr;
            Node* curr = head;
            std::int64_t index = 0;
            while (curr != nullptr && index < pos) {
                prev = curr;
                curr = curr->next;
                ++index;
            }
            Node* node = make_node(value, curr);
            if (prev == nullptr) {
                head = node;
            } else {
                prev->next = node;
            }
        } else if (op == "r") {
            Node* prev = nullptr;
            Node* curr = head;
            while (curr != nullptr) {
                Node* next = curr->next;
                curr->next = prev;
                prev = curr;
                curr = next;
            }
            head = prev;
        }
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
