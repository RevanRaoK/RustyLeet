import sys


def sort_count(values: list[int], l: int, r: int, tmp: list[int]) -> int:
    if r - l <= 1:
        return 0
    m = l + (r - l) // 2
    inversions = sort_count(values, l, m, tmp) + sort_count(values, m, r, tmp)
    i = l
    j = m
    k = l
    while i < m and j < r:
        if values[i] <= values[j]:
            tmp[k] = values[i]
            i += 1
        else:
            tmp[k] = values[j]
            inversions += m - i
            j += 1
        k += 1
    while i < m:
        tmp[k] = values[i]
        i += 1
        k += 1
    while j < r:
        tmp[k] = values[j]
        j += 1
        k += 1
    for t in range(l, r):
        values[t] = tmp[t]
    return inversions


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    tmp = [0] * n
    count = sort_count(values, 0, n, tmp) if n > 1 else 0
    sys.stdout.write(f"{count}\n")


if __name__ == "__main__":
    main()
