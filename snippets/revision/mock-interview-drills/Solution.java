import java.io.IOException;
import java.nio.charset.StandardCharsets;

public class Solution {
    public static void main(String[] args) throws IOException {
        String text = new String(System.in.readAllBytes(), StandardCharsets.UTF_8).trim();
        if (text.isEmpty()) {
            return;
        }
        String[] tokens = text.split("\\s+");
        int n = Integer.parseInt(tokens[0]);
        long[] values = new long[n];
        for (int i = 0; i < n; i++) {
            values[i] = Long.parseLong(tokens[i + 1]);
        }
        if (n == 0) {
            System.out.println();
            return;
        }
        int slow = 0;
        for (int fast = 1; fast < n; fast++) {
            if (values[fast] != values[slow]) {
                slow++;
                values[slow] = values[fast];
            }
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i <= slow; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(values[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
