import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    result = [-1] * n
    stack: list[int] = []
    for i in range(n):
        while stack and values[stack[-1]] < values[i]:
            result[stack.pop()] = values[i]
        stack.append(i)
    sys.stdout.write(" ".join(str(value) for value in result) + "\n")


if __name__ == "__main__":
    main()
