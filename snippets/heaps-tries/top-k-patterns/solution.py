import sys


def sift_down(heap: list[int], i: int) -> None:
    while True:
        smallest = i
        left = 2 * i + 1
        right = 2 * i + 2
        if left < len(heap) and heap[left] < heap[smallest]:
            smallest = left
        if right < len(heap) and heap[right] < heap[smallest]:
            smallest = right
        if smallest == i:
            break
        heap[i], heap[smallest] = heap[smallest], heap[i]
        i = smallest


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if len(tokens) < 2:
        return
    n = int(tokens[0])
    k = max(0, min(int(tokens[1]), n))
    values = [int(t) for t in tokens[2:2 + n]]
    heap: list[int] = []
    for value in values:
        if len(heap) < k:
            heap.append(value)
            pos = len(heap) - 1
            while pos > 0:
                parent = (pos - 1) // 2
                if heap[parent] <= heap[pos]:
                    break
                heap[parent], heap[pos] = heap[pos], heap[parent]
                pos = parent
        elif k > 0 and value > heap[0]:
            heap[0] = value
            sift_down(heap, 0)
    heap.sort(reverse=True)
    sys.stdout.write(" ".join(str(v) for v in heap) + "\n")


if __name__ == "__main__":
    main()
