import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String[] tokens = input.toString().trim().split("\\s+");
        if (tokens.length < 2 || tokens[0].isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens[0]);
        int m = Integer.parseInt(tokens[1]);
        long[] a = new long[n];
        long[] b = new long[m];
        int pos = 2;
        for (int i = 0; i < n; i++) {
            a[i] = Long.parseLong(tokens[pos++]);
        }
        for (int j = 0; j < m; j++) {
            b[j] = Long.parseLong(tokens[pos++]);
        }
        int[] prev = new int[m + 1];
        int[] cur = new int[m + 1];
        for (int i = 1; i <= n; i++) {
            cur[0] = 0;
            for (int j = 1; j <= m; j++) {
                if (a[i - 1] == b[j - 1]) {
                    cur[j] = prev[j - 1] + 1;
                } else {
                    cur[j] = prev[j] > cur[j - 1] ? prev[j] : cur[j - 1];
                }
            }
            int[] tmp = prev;
            prev = cur;
            cur = tmp;
        }
        System.out.print(prev[m] + "\n");
    }
}
