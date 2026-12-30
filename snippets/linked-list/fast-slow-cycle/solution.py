import sys


class Node:
    __slots__ = ("value", "next")

    def __init__(self, value: int, nxt: "Node | None" = None) -> None:
        self.value = value
        self.next = nxt


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    pos = 0
    n = int(data[pos])
    pos += 1
    nodes: list[Node] = []
    for _ in range(n):
        nodes.append(Node(int(data[pos])))
        pos += 1
    for i in range(n - 1):
        nodes[i].next = nodes[i + 1]
    link = int(data[pos]) if pos < len(data) else -1
    if n > 0 and 0 <= link < n:
        nodes[-1].next = nodes[link]
    head = nodes[0] if n > 0 else None
    slow = head
    fast = head
    found = False
    while fast is not None and fast.next is not None:
        slow = slow.next
        fast = fast.next.next
        if slow is fast:
            found = True
            break
    if not found:
        sys.stdout.write("no cycle\n")
        return
    slow = head
    while slow is not fast:
        slow = slow.next
        fast = fast.next
    entry = 0
    curr = head
    while curr is not slow:
        entry += 1
        curr = curr.next
    sys.stdout.write(f"cycle at {entry}\n")


if __name__ == "__main__":
    main()
