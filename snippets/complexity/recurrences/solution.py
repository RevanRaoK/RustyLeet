import sys


def solve(n: int) -> int:
    if n <= 1:
        return 0
    left = n // 2
    right = n - left
    return solve(left) + solve(right) + n


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    if n < 0:
        n = 0
    print(solve(n))


if __name__ == "__main__":
    main()
