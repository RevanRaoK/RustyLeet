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
    q = int(data[pos])
    pos += 1
    for _ in range(q):
        op = data[pos]
        pos += 1
        if op == b"d":
            value = int(data[pos])
            pos += 1
            prev: Node | None = None
            curr = head
            while curr is not None and curr.value != value:
                prev = curr
                curr = curr.next
            if curr is not None:
                if prev is None:
                    head = curr.next
                else:
                    prev.next = curr.next
        elif op == b"i":
            target = int(data[pos])
            value = int(data[pos + 1])
            pos += 2
            prev = None
            curr = head
            index = 0
            while curr is not None and index < target:
                prev = curr
                curr = curr.next
                index += 1
            node = Node(value, curr)
            if prev is None:
                head = node
            else:
                prev.next = node
        elif op == b"r":
            prev = None
            curr = head
            while curr is not None:
                nxt = curr.next
                curr.next = prev
                prev = curr
                curr = nxt
            head = prev
    values: list[str] = []
    curr = head
    while curr is not None:
        values.append(str(curr.value))
        curr = curr.next
    sys.stdout.write(" ".join(values) + "\n")


if __name__ == "__main__":
    main()
