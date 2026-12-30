import sys


def power_mod(base: int, exp: int, mod: int) -> int:
    if exp == 0:
        return 1 % mod
    half = power_mod(base, exp // 2, mod)
    result = (half * half) % mod
    if exp % 2 != 0:
        result = (result * (base % mod)) % mod
    return result


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if len(data) < 3:
        return
    base = int(data[0])
    exp = int(data[1])
    mod = int(data[2])
    if mod <= 0:
        mod = 1
    if base < 0:
        base %= mod
    print(power_mod(base, exp, mod))


if __name__ == "__main__":
    main()
