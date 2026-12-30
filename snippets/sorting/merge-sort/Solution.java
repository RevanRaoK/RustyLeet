import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static void merge(long[] a, long[] tmp, int l, int m, int r) {
        int i = l;
        int j = m;
        int k = l;
        while (i < m && j < r) {
            if (a[i] <= a[j]) {
                tmp[k] = a[i];
                i++;
            } else {
                tmp[k] = a[j];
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
    }

    private static void mergeSort(long[] a, long[] tmp, int l, int r) {
        if (r - l <= 1) {
            return;
        }
        int m = l + (r - l) / 2;
        mergeSort(a, tmp, l, m);
        mergeSort(a, tmp, m, r);
        merge(a, tmp, l, m, r);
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
            long[] tmp = new long[n];
            mergeSort(a, tmp, 0, n);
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
