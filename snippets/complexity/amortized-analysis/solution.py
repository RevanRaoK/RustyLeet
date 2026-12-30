import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    if n < 0:
        n = 0
    capacity = 0
    size = 0
    copies = 0
    for _ in range(n):
        if size == capacity:
            if capacity == 0:
                capacity = 1
            else:
                copies += size
                capacity *= 2
        size += 1
    print(capacity, copies)


if __name__ == "__main__":
    main()
