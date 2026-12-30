import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    private long[] data = new long[16];
    private int size;

    private void ensureCapacity() {
        if (size < data.length) {
            return;
        }
        long[] grown = new long[data.length * 2];
        System.arraycopy(data, 0, grown, 0, size);
        data = grown;
    }

    private void push(long value) {
        ensureCapacity();
        int i = size++;
        data[i] = value;
        while (i > 0) {
            int parent = (i - 1) / 2;
            if (data[parent] <= data[i]) {
                break;
            }
            long tmp = data[parent];
            data[parent] = data[i];
            data[i] = tmp;
            i = parent;
        }
    }

    private Long pop() {
        if (size == 0) {
            return null;
        }
        long top = data[0];
        size--;
        if (size > 0) {
            data[0] = data[size];
            int i = 0;
            while (true) {
                int smallest = i;
                int left = 2 * i + 1;
                int right = 2 * i + 2;
                if (left < size && data[left] < data[smallest]) {
                    smallest = left;
                }
                if (right < size && data[right] < data[smallest]) {
                    smallest = right;
                }
                if (smallest == i) {
                    break;
                }
                long tmp = data[i];
                data[i] = data[smallest];
                data[smallest] = tmp;
                i = smallest;
            }
        }
        return top;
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
        if (tokens.isEmpty()) {
            return;
        }
        Solution heap = new Solution();
        int q = Integer.parseInt(tokens.get(0));
        int idx = 1;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < q; i++) {
            String op = tokens.get(idx++);
            if (op.equals("P")) {
                heap.push(Long.parseLong(tokens.get(idx++)));
            } else if (op.equals("O")) {
                Long value = heap.pop();
                if (value == null) {
                    out.append("empty\n");
                } else {
                    out.append(value).append('\n');
                }
            } else if (op.equals("T")) {
                if (heap.size == 0) {
                    out.append("empty\n");
                } else {
                    out.append(heap.data[0]).append('\n');
                }
            } else if (op.equals("A")) {
                if (heap.size == 0) {
                    out.append("empty\n");
                } else {
                    for (int k = 0; k < heap.size; k++) {
                        if (k > 0) {
                            out.append(' ');
                        }
                        out.append(heap.data[k]);
                    }
                    out.append('\n');
                }
            }
        }
        System.out.print(out);
    }
}
