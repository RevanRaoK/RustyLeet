import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    target = int(data[1 + n])
    l = 0
    r = n
    while l + 1 < r:
        right = r - 1
        total = values[l] + values[right]
        if total == target:
            sys.stdout.write(f"{l} {right}\n")
            return
        if total < target:
            l += 1
        else:
            r -= 1
    sys.stdout.write("-1\n")


if __name__ == "__main__":
    main()
