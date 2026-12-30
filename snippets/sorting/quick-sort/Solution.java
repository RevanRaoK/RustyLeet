import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static void quickSort(long[] a, int lo, int hi) {
        if (lo >= hi) {
            return;
        }
        int mid = lo + (hi - lo) / 2;
        long x = a[lo];
        long y = a[mid];
        long z = a[hi];
        if (x > y) {
            long temp = x;
            x = y;
            y = temp;
        }
        if (y > z) {
            long temp = y;
            y = z;
            z = temp;
        }
        if (x > y) {
            long temp = x;
            x = y;
            y = temp;
        }
        long pivot = y;
        int lt = lo;
        int i = lo;
        int gt = hi;
        while (i <= gt) {
            if (a[i] < pivot) {
                long temp = a[lt];
                a[lt] = a[i];
                a[i] = temp;
                lt++;
                i++;
            } else if (a[i] > pivot) {
                long temp = a[gt];
                a[gt] = a[i];
                a[i] = temp;
                gt--;
            } else {
                i++;
            }
        }
        if (lo < lt) {
            quickSort(a, lo, lt - 1);
        }
        if (gt < hi) {
            quickSort(a, gt + 1, hi);
        }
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
        if (n > 1) {
            quickSort(a, 0, n - 1);
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < n; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(a[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
