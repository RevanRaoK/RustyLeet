import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

public class Solution {
    private static void siftDown(long[] heap, int size, int i) {
        while (true) {
            int smallest = i;
            int left = 2 * i + 1;
            int right = 2 * i + 2;
            if (left < size && heap[left] < heap[smallest]) {
                smallest = left;
            }
            if (right < size && heap[right] < heap[smallest]) {
                smallest = right;
            }
            if (smallest == i) {
                break;
            }
            long tmp = heap[i];
            heap[i] = heap[smallest];
            heap[smallest] = tmp;
            i = smallest;
        }
    }

    private static List<String> readTokens() throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        List<String> tokens = new ArrayList<>();
        String line;
        while ((line = reader.readLine()) != null) {
            for (String part : line.trim().split("\\s+")) {
                if (!part.isEmpty()) {
                    tokens.add(part);
                }
            }
        }
        return tokens;
    }

    public static void main(String[] args) throws IOException {
        List<String> tokens = readTokens();
        if (tokens.size() < 2) {
            return;
        }
        int n = Integer.parseInt(tokens.get(0));
        long kInput = Long.parseLong(tokens.get(1));
        int k = kInput > 0 ? (int) Math.min(kInput, n) : 0;
        long[] heap = new long[k];
        int size = 0;
        for (int i = 0; i < n; i++) {
            long value = Long.parseLong(tokens.get(2 + i));
            if (size < k) {
                heap[size] = value;
                int pos = size++;
                while (pos > 0) {
                    int parent = (pos - 1) / 2;
                    if (heap[parent] <= heap[pos]) {
                        break;
                    }
                    long tmp = heap[parent];
                    heap[parent] = heap[pos];
                    heap[pos] = tmp;
                    pos = parent;
                }
            } else if (k > 0 && value > heap[0]) {
                heap[0] = value;
                siftDown(heap, size, 0);
            }
        }
        if (size > 1) {
            Arrays.sort(heap, 0, size);
        }
        StringBuilder out = new StringBuilder();
        for (int i = size - 1; i >= 0; i--) {
            if (i != size - 1) {
                out.append(' ');
            }
            out.append(heap[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
