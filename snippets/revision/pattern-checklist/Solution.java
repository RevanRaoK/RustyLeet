import java.io.IOException;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static int lowerBound(long[] values, long target) {
        int lo = 0;
        int hi = values.length - 1;
        int answer = values.length;
        while (lo <= hi) {
            int mid = lo + (hi - lo) / 2;
            if (values[mid] < target) {
                lo = mid + 1;
            } else {
                answer = mid;
                hi = mid - 1;
            }
        }
        return answer;
    }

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
        long target = Long.parseLong(tokens[n + 1]);
        System.out.println(lowerBound(values, target));
    }
}
