import sys


def gcd(a: int, b: int) -> int:
    if b == 0:
        return a
    return gcd(b, a % b)


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    a = int(data[0])
    b = int(data[1])
    if a < 0 or b < 0:
        raise SystemExit(1)
    sys.stdout.write(f"{gcd(a, b)}\n")


if __name__ == "__main__":
    main()
