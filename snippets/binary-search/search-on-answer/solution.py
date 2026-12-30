import sys


def can_ship(weights: list[int], days: int, capacity: int) -> bool:
    used_days = 1
    load = 0
    for weight in weights:
        if load + weight > capacity:
            used_days += 1
            load = weight
        else:
            load += weight
    return used_days <= days


def min_capacity(weights: list[int], days: int) -> int:
    if not weights:
        return 0
    lo = max(weights)
    hi = sum(weights)
    while lo < hi:
        mid = lo + (hi - lo) // 2
        if can_ship(weights, days, mid):
            hi = mid
        else:
            lo = mid + 1
    return lo


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    days = int(data[1])
    weights = [int(token) for token in data[2:2 + n]]
    sys.stdout.write(f"{min_capacity(weights, days)}\n")


if __name__ == "__main__":
    main()
