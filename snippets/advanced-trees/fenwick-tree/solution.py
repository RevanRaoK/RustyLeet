import sys


class Fenwick:
    def __init__(self, values: list[int]) -> None:
        self.n = len(values)
        self.bit = [0] * (self.n + 1)
        for i in range(1, self.n + 1):
            self.bit[i] += values[i - 1]
            parent = i + (i & -i)
            if parent <= self.n:
                self.bit[parent] += self.bit[i]

    def add(self, index: int, delta: int) -> None:
        i = index + 1
        while i <= self.n:
            self.bit[i] += delta
            i += i & -i

    def prefix_sum(self, count: int) -> int:
        result = 0
        i = count
        while i > 0:
            result += self.bit[i]
            i -= i & -i
        return result

    def range_sum(self, left: int, right: int) -> int:
        return self.prefix_sum(right + 1) - self.prefix_sum(left)


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    n = int(tokens[0])
    values = [int(t) for t in tokens[1:1 + n]]
    fenwick = Fenwick(values)
    idx = 1 + n
    if idx >= len(tokens):
        return
    q = int(tokens[idx])
    idx += 1
    out: list[str] = []
    for _ in range(q):
        op = tokens[idx].decode()
        a = int(tokens[idx + 1])
        b = int(tokens[idx + 2])
        idx += 3
        if op == "U":
            fenwick.add(a, b)
        elif op == "S":
            out.append(str(fenwick.range_sum(a, b)))
    sys.stdout.write("".join(line + "\n" for line in out))


if __name__ == "__main__":
    main()
