import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    durations = [int(token) for token in data[1:1 + n]]
    order = sorted(range(n), key=lambda idx: (durations[idx], idx))
    total = 0
    elapsed = 0
    for idx in order:
        elapsed += durations[idx]
        total += elapsed
    sys.stdout.write(f"{total}\n" + " ".join(str(idx + 1) for idx in order) + "\n")


if __name__ == "__main__":
    main()
