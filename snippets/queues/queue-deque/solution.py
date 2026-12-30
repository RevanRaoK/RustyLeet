import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    pos = 0
    q = int(data[pos])
    pos += 1
    capacity = q + 1
    buffer = [0] * capacity
    head = 0
    length = 0
    out: list[str] = []
    for _ in range(q):
        op = data[pos]
        pos += 1
        if op == b"push_front":
            value = int(data[pos])
            pos += 1
            head = (head + capacity - 1) % capacity
            buffer[head] = value
            length += 1
        elif op == b"push_back":
            value = int(data[pos])
            pos += 1
            buffer[(head + length) % capacity] = value
            length += 1
        elif op == b"pop_front":
            if length == 0:
                out.append("empty")
            else:
                out.append(str(buffer[head]))
                head = (head + 1) % capacity
                length -= 1
        elif op == b"pop_back":
            if length == 0:
                out.append("empty")
            else:
                length -= 1
                out.append(str(buffer[(head + length) % capacity]))
        elif op == b"front":
            if length == 0:
                out.append("empty")
            else:
                out.append(str(buffer[head]))
        elif op == b"back":
            if length == 0:
                out.append("empty")
            else:
                out.append(str(buffer[(head + length - 1) % capacity]))
        elif op == b"size":
            out.append(str(length))
    remainder = [str(buffer[(head + i) % capacity]) for i in range(length)]
    out.append(" ".join(remainder))
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
