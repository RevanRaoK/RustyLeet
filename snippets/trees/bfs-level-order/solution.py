import sys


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
    levels: list[list[int]] = []
    if root >= 0:
        queue = [root]
        head = 0
        while head < len(queue):
            width = len(queue) - head
            level: list[int] = []
            for _ in range(width):
                cur = queue[head]
                head += 1
                level.append(values[cur])
                if left[cur] >= 0:
                    queue.append(left[cur])
                if right[cur] >= 0:
                    queue.append(right[cur])
            levels.append(level)
    out = [f"levels={len(levels)}"]
    for depth, level in enumerate(levels):
        out.append(f"level {depth}:" + "".join(f" {value}" for value in level))
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
