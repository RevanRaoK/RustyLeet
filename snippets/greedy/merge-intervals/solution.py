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
    intervals.sort(key=lambda item: (item[0], item[1], item[2]))
    merged: list[list[int]] = []
    for start, end, _index in intervals:
        if merged and start <= merged[-1][1]:
            if end > merged[-1][1]:
                merged[-1][1] = end
        else:
            merged.append([start, end])
    lines = [str(len(merged))]
    lines.extend(f"{start} {end}" for start, end in merged)
    sys.stdout.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
