import sys


class MinHeap:
    def __init__(self) -> None:
        self.data: list[int] = []

    def push(self, value: int) -> None:
        self.data.append(value)
        i = len(self.data) - 1
        while i > 0:
            parent = (i - 1) // 2
            if self.data[parent] <= self.data[i]:
                break
            self.data[parent], self.data[i] = self.data[i], self.data[parent]
            i = parent

    def pop(self) -> int | None:
        if not self.data:
            return None
        top = self.data[0]
        last = self.data.pop()
        if self.data:
            self.data[0] = last
            i = 0
            while True:
                smallest = i
                left = 2 * i + 1
                right = 2 * i + 2
                if left < len(self.data) and self.data[left] < self.data[smallest]:
                    smallest = left
                if right < len(self.data) and self.data[right] < self.data[smallest]:
                    smallest = right
                if smallest == i:
                    break
                self.data[i], self.data[smallest] = self.data[smallest], self.data[i]
                i = smallest
        return top


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    q = int(tokens[0])
    idx = 1
    heap = MinHeap()
    out: list[str] = []
    for _ in range(q):
        op = tokens[idx].decode()
        idx += 1
        if op == "P":
            heap.push(int(tokens[idx]))
            idx += 1
        elif op == "O":
            value = heap.pop()
            out.append("empty" if value is None else str(value))
        elif op == "T":
            out.append("empty" if not heap.data else str(heap.data[0]))
        elif op == "A":
            out.append(" ".join(str(v) for v in heap.data) if heap.data else "empty")
    sys.stdout.write("".join(line + "\n" for line in out))


if __name__ == "__main__":
    main()
