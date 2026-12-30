import sys


def floor_log2(n: int) -> int:
    lg = 0
    while n > 1:
        n >>= 1
        lg += 1
    return lg


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    lg = floor_log2(n)
    print(lg, n, n * lg, n * n)


if __name__ == "__main__":
    main()
