import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    s = data[1].decode("ascii") if n > 0 else ""
    counts = [0] * 26
    for ch in s:
        counts[ord(ch) - ord("a")] += 1
    for ch in s:
        if counts[ord(ch) - ord("a")] == 1:
            sys.stdout.write(ch + "\n")
            return
    sys.stdout.write("-1\n")


if __name__ == "__main__":
    main()
