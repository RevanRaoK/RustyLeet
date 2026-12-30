import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    k = int(data[1 + n]) if 1 + n < len(data) else 0
    maxima: list[int] = []
    if 0 < k <= n:
        deque: list[int] = [0] * n
        head = 0
        tail = 0
        for i in range(n):
            while tail > head and i - deque[head] >= k:
                head += 1
            while tail > head and values[deque[tail - 1]] <= values[i]:
                tail -= 1
            deque[tail] = i
            tail += 1
            if i + 1 >= k:
                maxima.append(values[deque[head]])
    sys.stdout.write(" ".join(str(value) for value in maxima) + "\n")


if __name__ == "__main__":
    main()
