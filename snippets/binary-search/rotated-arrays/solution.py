import sys


def rotated_search(values: list[int], target: int) -> int:
    lo = 0
    hi = len(values) - 1
    while lo <= hi:
        mid = lo + (hi - lo) // 2
        value = values[mid]
        if value == target:
            return mid
        left = values[lo]
        right = values[hi]
        if left == value and value == right:
            lo += 1
            hi -= 1
        elif left <= value:
            if left <= target and target < value:
                hi = mid - 1
            else:
                lo = mid + 1
        else:
            if value < target and target <= right:
                lo = mid + 1
            else:
                hi = mid - 1
    return -1


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    target = int(data[1])
    values = [int(token) for token in data[2:2 + n]]
    sys.stdout.write(f"{rotated_search(values, target)}\n")


if __name__ == "__main__":
    main()
