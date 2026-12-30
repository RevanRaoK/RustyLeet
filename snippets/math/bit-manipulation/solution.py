import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    xor_total = 0
    bit_total = 0
    for token in data[1:1 + n]:
        value = int(token)
        xor_total ^= value
        bit_total += value.bit_count()
    print(xor_total, bit_total)


if __name__ == "__main__":
    main()
