import sys


def gcd(a: int, b: int) -> int:
    if b == 0:
        return a
    return gcd(b, a % b)


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if len(data) < 2:
        return
    a = abs(int(data[0]))
    b = abs(int(data[1]))
    g = gcd(a, b)
    l = 0 if g == 0 else (a // g) * b
    print(g, l)


if __name__ == "__main__":
    main()
