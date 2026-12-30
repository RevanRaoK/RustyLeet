import sys


def preorder(values: list[int], left: list[int], right: list[int], node: int, out: list[int]) -> None:
    if node < 0:
        return
    out.append(values[node])
    preorder(values, left, right, left[node], out)
    preorder(values, left, right, right[node], out)


def inorder(values: list[int], left: list[int], right: list[int], node: int, out: list[int]) -> None:
    if node < 0:
        return
    inorder(values, left, right, left[node], out)
    out.append(values[node])
    inorder(values, left, right, right[node], out)


def postorder(values: list[int], left: list[int], right: list[int], node: int, out: list[int]) -> None:
    if node < 0:
        return
    postorder(values, left, right, left[node], out)
    postorder(values, left, right, right[node], out)
    out.append(values[node])


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    slots = int(tokens[0])
    values: list[int] = []
    left: list[int] = []
    right: list[int] = []
    slot_of = [-1] * slots
    root = -1
    for i in range(slots):
        token = tokens[1 + i]
        if token == b"null":
            continue
        if i > 0 and slot_of[(i - 1) // 2] == -1:
            continue
        node = len(values)
        values.append(int(token))
        left.append(-1)
        right.append(-1)
        slot_of[i] = node
        if i == 0:
            root = node
        else:
            parent = slot_of[(i - 1) // 2]
            if i % 2 == 1:
                left[parent] = node
            else:
                right[parent] = node
    pre: list[int] = []
    ino: list[int] = []
    post: list[int] = []
    level: list[int] = []
    if root >= 0:
        preorder(values, left, right, root, pre)
        inorder(values, left, right, root, ino)
        postorder(values, left, right, root, post)
        queue = [root]
        head = 0
        while head < len(queue):
            cur = queue[head]
            head += 1
            level.append(values[cur])
            if left[cur] >= 0:
                queue.append(left[cur])
            if right[cur] >= 0:
                queue.append(right[cur])
    lines = [
        " ".join(str(v) for v in pre),
        " ".join(str(v) for v in ino),
        " ".join(str(v) for v in post),
        " ".join(str(v) for v in level),
    ]
    sys.stdout.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
