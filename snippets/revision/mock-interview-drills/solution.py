import sys


def deduplicate(values: list[int]) -> list[int]:
    if not values:
        return []
    slow = 0
    for fast in range(1, len(values)):
        if values[fast] != values[slow]:
            slow += 1
            values[slow] = values[fast]
    return values[:slow + 1]


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    unique = deduplicate(values)
    sys.stdout.write(" ".join(str(value) for value in unique) + "\n")


if __name__ == "__main__":
    main()
