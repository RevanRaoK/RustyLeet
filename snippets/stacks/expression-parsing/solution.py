import sys


def precedence(op: str) -> int:
    if op == "+" or op == "-":
        return 1
    return 2


def apply_op(values: list[int], op: str) -> bool:
    if len(values) < 2:
        return False
    right = values.pop()
    left = values.pop()
    if op == "+":
        combined = left + right
    elif op == "-":
        combined = left - right
    elif op == "*":
        combined = left * right
    elif op == "/":
        if right == 0:
            return False
        quotient = abs(left) // abs(right)
        combined = quotient if (left >= 0) == (right >= 0) else -quotient
    else:
        return False
    values.append(combined)
    return True


def main() -> None:
    raw = sys.stdin.read()
    if not raw.strip():
        sys.stdout.write("0\n")
        return
    values: list[int] = []
    ops: list[str] = []
    ok = True
    i = 0
    while i < len(raw) and ok:
        c = raw[i]
        if c.isspace():
            i += 1
        elif "0" <= c <= "9":
            number = 0
            while i < len(raw) and "0" <= raw[i] <= "9":
                number = number * 10 + (ord(raw[i]) - ord("0"))
                i += 1
            values.append(number)
        elif c == "(":
            ops.append(c)
            i += 1
        elif c == ")":
            while ok and ops and ops[-1] != "(":
                op = ops.pop()
                if not apply_op(values, op):
                    ok = False
            if ok:
                if not ops or ops[-1] != "(":
                    ok = False
                else:
                    ops.pop()
            i += 1
        elif c in "+-*/":
            while ok and ops and ops[-1] != "(" and precedence(ops[-1]) >= precedence(c):
                op = ops.pop()
                if not apply_op(values, op):
                    ok = False
            if ok:
                ops.append(c)
            i += 1
        else:
            ok = False
    while ok and ops:
        op = ops.pop()
        if op == "(" or not apply_op(values, op):
            ok = False
    if not ok or len(values) != 1:
        sys.stdout.write("error\n")
        return
    sys.stdout.write(str(values[0]) + "\n")


if __name__ == "__main__":
    main()
