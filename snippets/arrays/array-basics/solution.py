import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    target = int(data[1 + n])
    write = 0
    for i in range(n):
        if values[i] != target:
            values[write] = values[i]
            write += 1
    sys.stdout.write(f"{write}\n")
    sys.stdout.write(" ".join(str(values[i]) for i in range(write)) + "\n")


if __name__ == "__main__":
    main()
