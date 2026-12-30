import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    limit = int(data[1 + n])
    left = 0
    total = 0
    best_len = 0
    best_left = 0
    for right in range(n):
        total += values[right]
        while total > limit and left <= right:
            total -= values[left]
            left += 1
        length = right - left + 1 if left <= right else 0
        if length > best_len:
            best_len = length
            best_left = left
    sys.stdout.write(f"{best_len} {best_left}\n")


if __name__ == "__main__":
    main()
