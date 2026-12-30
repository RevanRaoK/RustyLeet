import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder raw = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            raw.append(line).append(' ');
        }
        String trimmed = raw.toString().trim();
        if (trimmed.isEmpty()) {
            return;
        }
        String[] tokens = trimmed.split("\\s+");
        int pos = 0;
        int n = Integer.parseInt(tokens[pos++]);
        long[] values = new long[n];
        for (int i = 0; i < n; i++) {
            values[i] = Long.parseLong(tokens[pos++]);
        }
        long[] result = new long[n];
        for (int i = 0; i < n; i++) {
            result[i] = -1;
        }
        int[] stack = new int[n];
        int top = 0;
        for (int i = 0; i < n; i++) {
            while (top > 0 && values[stack[top - 1]] < values[i]) {
                result[stack[top - 1]] = values[i];
                top--;
            }
            stack[top++] = i;
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < n; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(result[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
