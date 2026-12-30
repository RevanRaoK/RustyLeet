import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if len(data) < 3:
        return
    rows = int(data[0])
    cols = int(data[1])
    line_size = int(data[2])
    if line_size < 1:
        line_size = 1
    total = rows * cols
    row_misses = 0
    previous = -1
    for address in range(total):
        line = address // line_size
        if line != previous:
            row_misses += 1
            previous = line
    col_misses = 0
    previous = -1
    for col in range(cols):
        for row in range(rows):
            address = row * cols + col
            line = address // line_size
            if line != previous:
                col_misses += 1
                previous = line
    print(row_misses, col_misses)


if __name__ == "__main__":
    main()
