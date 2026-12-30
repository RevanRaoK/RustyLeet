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
    head: Node | None = None
    tail: Node | None = None
    for _ in range(n):
        node = Node(int(data[pos]))
        pos += 1
        if head is None:
            head = node
        else:
            tail.next = node
        tail = node
    k = int(data[pos])
    if k > 1:
        length = 0
        scan = head
        while scan is not None:
            length += 1
            scan = scan.next
        dummy = Node(0, head)
        group_prev = dummy
        remaining = length
        while remaining >= k:
            first = group_prev.next
            prev: Node | None = None
            curr = first
            for _ in range(k):
                nxt = curr.next
                curr.next = prev
                prev = curr
                curr = nxt
            group_prev.next = prev
            first.next = curr
            group_prev = first
            remaining -= k
        head = dummy.next
    values: list[str] = []
    curr = head
    while curr is not None:
        values.append(str(curr.value))
        curr = curr.next
    sys.stdout.write(" ".join(values) + "\n")


if __name__ == "__main__":
    main()
