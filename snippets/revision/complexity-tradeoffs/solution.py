import sys


def fib(n: int, memo: dict[int, int]) -> int:
    if n <= 1:
        return n
    if n in memo:
        return memo[n]
    value = fib(n - 1, memo) + fib(n - 2, memo)
    memo[n] = value
    return value


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    sys.stdout.write(f"{fib(n, {})}\n")


if __name__ == "__main__":
    main()
