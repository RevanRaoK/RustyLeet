import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static int rotatedSearch(long[] a, long target) {
        int lo = 0;
        int hi = a.length - 1;
        while (lo <= hi) {
            int mid = lo + (hi - lo) / 2;
            long value = a[mid];
            if (value == target) {
                return mid;
            }
            long left = a[lo];
            long right = a[hi];
            if (left == value && value == right) {
                lo++;
                hi--;
            } else if (left <= value) {
                if (left <= target && target < value) {
                    hi = mid - 1;
                } else {
                    lo = mid + 1;
                }
            } else {
                if (value < target && target <= right) {
                    lo = mid + 1;
                } else {
                    hi = mid - 1;
                }
            }
        }
        return -1;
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
        long target = Long.parseLong(tokens[1]);
        long[] a = new long[n];
        for (int i = 0; i < n; i++) {
            a[i] = Long.parseLong(tokens[i + 2]);
        }
        System.out.println(rotatedSearch(a, target));
    }
}
