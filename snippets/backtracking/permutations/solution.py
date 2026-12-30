import sys


def emit_permutation(current: list[int]) -> None:
    sys.stdout.write(" ".join(str(value) for value in current) + "\n")


def permute(values: list[int], used: list[bool], current: list[int]) -> None:
    if len(current) == len(values):
        emit_permutation(current)
        return
    for index, value in enumerate(values):
        if used[index]:
            continue
        used[index] = True
        current.append(value)
        permute(values, used, current)
        current.pop()
        used[index] = False


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = sorted({int(token) for token in data[1:1 + n]})
    permute(values, [False] * len(values), [])


if __name__ == "__main__":
    main()
