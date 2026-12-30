import sys


class Bst:
    def __init__(self) -> None:
        self.values: list[int] = []
        self.left: list[int] = []
        self.right: list[int] = []
        self.root = -1

    def add(self, value: int) -> int:
        node = len(self.values)
        self.values.append(value)
        self.left.append(-1)
        self.right.append(-1)
        return node

    def insert(self, value: int) -> None:
        if self.root < 0:
            self.root = self.add(value)
            return
        cur = self.root
        while True:
            current = self.values[cur]
            if value == current:
                return
            if value < current:
                if self.left[cur] < 0:
                    self.left[cur] = self.add(value)
                    return
                cur = self.left[cur]
            else:
                if self.right[cur] < 0:
                    self.right[cur] = self.add(value)
                    return
                cur = self.right[cur]

    def find(self, value: int) -> int:
        cur = self.root
        while cur >= 0:
            current = self.values[cur]
            if value == current:
                return cur
            cur = self.left[cur] if value < current else self.right[cur]
        return -1

    def erase(self, value: int) -> None:
        parent = -1
        cur = self.root
        while cur >= 0 and self.values[cur] != value:
            parent = cur
            cur = self.left[cur] if value < self.values[cur] else self.right[cur]
        if cur < 0:
            return
        if self.left[cur] >= 0 and self.right[cur] >= 0:
            succ_parent = cur
            succ = self.right[cur]
            while self.left[succ] >= 0:
                succ_parent = succ
                succ = self.left[succ]
            self.values[cur] = self.values[succ]
            replacement = self.right[succ]
            if succ_parent == cur:
                self.right[succ_parent] = replacement
            else:
                self.left[succ_parent] = replacement
            return
        child = self.left[cur] if self.left[cur] >= 0 else self.right[cur]
        if parent < 0:
            self.root = child
        elif self.left[parent] == cur:
            self.left[parent] = child
        else:
            self.right[parent] = child

    def inorder(self) -> list[int]:
        out: list[int] = []
        stack: list[int] = []
        cur = self.root
        while cur >= 0 or stack:
            while cur >= 0:
                stack.append(cur)
                cur = self.left[cur]
            cur = stack.pop()
            out.append(self.values[cur])
            cur = self.right[cur]
        return out


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    q = int(tokens[0])
    idx = 1
    tree = Bst()
    out: list[str] = []
    for _ in range(q):
        op = tokens[idx].decode()
        idx += 1
        if op == "P":
            values = tree.inorder()
            out.append(" ".join(str(v) for v in values) if values else "empty")
        elif op == "S":
            x = int(tokens[idx])
            idx += 1
            out.append("yes" if tree.find(x) >= 0 else "no")
        elif op == "I":
            x = int(tokens[idx])
            idx += 1
            tree.insert(x)
        elif op == "D":
            x = int(tokens[idx])
            idx += 1
            tree.erase(x)
    sys.stdout.write("".join(line + "\n" for line in out))


if __name__ == "__main__":
    main()
