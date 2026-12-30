import sys

MOD1 = 1000000007
MOD2 = 1000000009
BASE = 131


def sub_hash(h: list[int], p: list[int], l: int, r: int, mod: int) -> int:
    value = (h[r] - (h[l] * p[r - l]) % mod) % mod
    if value < 0:
        value += mod
    return value


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    pos = 0
    n = int(data[pos])
    pos += 1
    s = data[pos].decode("ascii") if n > 0 else ""
    if n > 0:
        pos += 1
    h1 = [0] * (n + 1)
    h2 = [0] * (n + 1)
    p1 = [1] * (n + 1)
    p2 = [1] * (n + 1)
    for i in range(n):
        code = ord(s[i]) - ord("a") + 1
        h1[i + 1] = (h1[i] * BASE + code) % MOD1
        h2[i + 1] = (h2[i] * BASE + code) % MOD2
        p1[i + 1] = (p1[i] * BASE) % MOD1
        p2[i + 1] = (p2[i] * BASE) % MOD2
    q = int(data[pos])
    pos += 1
    out: list[str] = []
    for _ in range(q):
        l1 = int(data[pos])
        r1 = int(data[pos + 1])
        l2 = int(data[pos + 2])
        r2 = int(data[pos + 3])
        pos += 4
        len1 = r1 - l1
        len2 = r2 - l2
        if len1 != len2:
            out.append("0")
            continue
        a1 = sub_hash(h1, p1, l1, r1, MOD1)
        b1 = sub_hash(h1, p1, l2, r2, MOD1)
        a2 = sub_hash(h2, p2, l1, r1, MOD2)
        b2 = sub_hash(h2, p2, l2, r2, MOD2)
        equal = a1 == b1 and a2 == b2
        if equal:
            for t in range(len1):
                if s[l1 + t] != s[l2 + t]:
                    equal = False
                    break
        out.append("1" if equal else "0")
    sys.stdout.write("\n".join(out) + ("\n" if out else ""))


if __name__ == "__main__":
    main()
