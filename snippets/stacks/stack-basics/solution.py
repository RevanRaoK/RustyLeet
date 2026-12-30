import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    pos = 0
    q = int(data[pos])
    pos += 1
    stack: list[int] = []
    out: list[str] = []
    for _ in range(q):
        op = data[pos]
        pos += 1
        if op == b"push":
            stack.append(int(data[pos]))
            pos += 1
        elif op == b"pop":
            if not stack:
                out.append("empty")
            else:
                out.append(str(stack.pop()))
        elif op == b"top":
            if not stack:
                out.append("empty")
            else:
                out.append(str(stack[-1]))
        elif op == b"size":
            out.append(str(len(stack)))
    out.append(" ".join(str(value) for value in stack))
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
