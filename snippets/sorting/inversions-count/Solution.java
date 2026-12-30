import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static long sortCount(long[] a, long[] tmp, int l, int r) {
        if (r - l <= 1) {
            return 0;
        }
        int m = l + (r - l) / 2;
        long inversions = sortCount(a, tmp, l, m) + sortCount(a, tmp, m, r);
        int i = l;
        int j = m;
        int k = l;
        while (i < m && j < r) {
            if (a[i] <= a[j]) {
                tmp[k] = a[i];
                i++;
            } else {
                tmp[k] = a[j];
                inversions += (long) (m - i);
                j++;
            }
            k++;
        }
        while (i < m) {
            tmp[k] = a[i];
            i++;
            k++;
        }
        while (j < r) {
            tmp[k] = a[j];
            j++;
            k++;
        }
        for (int t = l; t < r; t++) {
            a[t] = tmp[t];
        }
        return inversions;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String[] tokens = input.toString().trim().split("\\s+");
        if (tokens.length == 0 || tokens[0].isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens[0]);
        long[] a = new long[n];
        for (int i = 0; i < n; i++) {
            a[i] = Long.parseLong(tokens[i + 1]);
        }
        long count = 0;
        if (n > 1) {
            long[] tmp = new long[n];
            count = sortCount(a, tmp, 0, n);
        }
        System.out.println(count);
    }
}
