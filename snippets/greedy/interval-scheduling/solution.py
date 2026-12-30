import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    intervals: list[tuple[int, int, int]] = []
    pos = 1
    for i in range(n):
        start = int(data[pos])
        end = int(data[pos + 1])
        pos += 2
        intervals.append((start, end, i))
    intervals.sort(key=lambda item: (item[1], item[0], item[2]))
    chosen: list[tuple[int, int]] = []
    has_last = False
    last_end = 0
    for start, end, _index in intervals:
        if not has_last or start >= last_end:
            chosen.append((start, end))
            last_end = end
            has_last = True
    lines = [str(len(chosen))]
    lines.extend(f"{start} {end}" for start, end in chosen)
    sys.stdout.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
