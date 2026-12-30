import sys


def quick_sort(a: list[int], lo: int, hi: int) -> None:
    if lo >= hi:
        return
    mid = lo + (hi - lo) // 2
    x = a[lo]
    y = a[mid]
    z = a[hi]
    if x > y:
        x, y = y, x
    if y > z:
        y, z = z, y
    if x > y:
        x, y = y, x
    pivot = y
    lt = lo
    i = lo
    gt = hi
    while i <= gt:
        if a[i] < pivot:
            a[lt], a[i] = a[i], a[lt]
            lt += 1
            i += 1
        elif a[i] > pivot:
            a[gt], a[i] = a[i], a[gt]
            gt -= 1
        else:
            i += 1
    if lo < lt:
        quick_sort(a, lo, lt - 1)
    if gt < hi:
        quick_sort(a, gt + 1, hi)


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    if n > 1:
        quick_sort(values, 0, n - 1)
    sys.stdout.write(" ".join(str(value) for value in values) + "\n")


if __name__ == "__main__":
    main()
