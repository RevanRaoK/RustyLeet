import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class Solution {
    private static final StringBuilder OUT = new StringBuilder();

    private static void emitPermutation(long[] current, int length) {
        for (int i = 0; i < length; i++) {
            if (i > 0) {
                OUT.append(' ');
            }
            OUT.append(current[i]);
        }
        OUT.append('\n');
    }

    private static void permute(long[] values, boolean[] used, long[] current, int length) {
        if (length == values.length) {
            emitPermutation(current, length);
            return;
        }
        for (int i = 0; i < values.length; i++) {
            if (used[i]) {
                continue;
            }
            used[i] = true;
            current[length] = values[i];
            permute(values, used, current, length + 1);
            used[i] = false;
        }
    }

    public static void main(String[] args) throws IOException {
        String text = new String(System.in.readAllBytes(), StandardCharsets.UTF_8).trim();
        if (text.isEmpty()) {
            return;
        }
        String[] tokens = text.split("\\s+");
        int n = Integer.parseInt(tokens[0]);
        long[] raw = new long[n];
        for (int i = 0; i < n; i++) {
            raw[i] = Long.parseLong(tokens[i + 1]);
        }
        Arrays.sort(raw);
        int count = 0;
        for (int i = 0; i < n; i++) {
            if (i == 0 || raw[i] != raw[i - 1]) {
                raw[count++] = raw[i];
            }
        }
        long[] values = Arrays.copyOf(raw, count);
        permute(values, new boolean[count], new long[count], 0);
        System.out.print(OUT);
    }
}
