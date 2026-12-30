import sys


def emit_subset(current: list[int]) -> None:
    sys.stdout.write(" ".join(str(value) for value in current) + "\n")


def enumerate_subsets(values: list[int], start: int, current: list[int]) -> None:
    emit_subset(current)
    for index in range(start, len(values)):
        current.append(values[index])
        enumerate_subsets(values, index + 1, current)
        current.pop()


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = sorted({int(token) for token in data[1:1 + n]})
    enumerate_subsets(values, 0, [])


if __name__ == "__main__":
    main()
