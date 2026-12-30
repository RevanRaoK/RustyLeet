import sys


def lower_bound(values: list[int], target: int) -> int:
    lo = 0
    hi = len(values) - 1
    answer = len(values)
    while lo <= hi:
        mid = lo + (hi - lo) // 2
        if values[mid] < target:
            lo = mid + 1
        else:
            answer = mid
            hi = mid - 1
    return answer


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    target = int(data[1 + n])
    sys.stdout.write(f"{lower_bound(values, target)}\n")


if __name__ == "__main__":
    main()
