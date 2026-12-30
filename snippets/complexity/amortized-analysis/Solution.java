import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        String line = reader.readLine();
        if (line == null || line.trim().isEmpty()) {
            return;
        }
        long n = Long.parseLong(line.trim().split("\\s+")[0]);
        if (n < 0) {
            n = 0;
        }
        long capacity = 0;
        long size = 0;
        long copies = 0;
        for (long push = 0; push < n; push++) {
            if (size == capacity) {
                if (capacity == 0) {
                    capacity = 1;
                } else {
                    copies += size;
                    capacity *= 2;
                }
            }
            size++;
        }
        System.out.println(capacity + " " + copies);
    }
}
