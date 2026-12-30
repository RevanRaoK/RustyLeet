import sys


def merge_sort(values: list[int], l: int, r: int, tmp: list[int]) -> None:
    if r - l <= 1:
        return
    m = l + (r - l) // 2
    merge_sort(values, l, m, tmp)
    merge_sort(values, m, r, tmp)
    i = l
    j = m
    k = l
    while i < m and j < r:
        if values[i] <= values[j]:
            tmp[k] = values[i]
            i += 1
        else:
            tmp[k] = values[j]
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


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    tmp = [0] * n
    if n > 1:
        merge_sort(values, 0, n, tmp)
    sys.stdout.write(" ".join(str(value) for value in values) + "\n")


if __name__ == "__main__":
    main()
