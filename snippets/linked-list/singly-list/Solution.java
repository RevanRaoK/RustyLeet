import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static final class Node {
        long value;
        Node next;

        Node(long value, Node next) {
            this.value = value;
            this.next = next;
        }
    }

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
        Node head = null;
        Node tail = null;
        for (int i = 0; i < n; i++) {
            Node node = new Node(Long.parseLong(tokens[pos++]), null);
            if (head == null) {
                head = node;
            } else {
                tail.next = node;
            }
            tail = node;
        }
        int q = Integer.parseInt(tokens[pos++]);
        for (int step = 0; step < q; step++) {
            String op = tokens[pos++];
            if (op.equals("d")) {
                long value = Long.parseLong(tokens[pos++]);
                Node prev = null;
                Node curr = head;
                while (curr != null && curr.value != value) {
                    prev = curr;
                    curr = curr.next;
                }
                if (curr != null) {
                    if (prev == null) {
                        head = curr.next;
                    } else {
                        prev.next = curr.next;
                    }
                }
            } else if (op.equals("i")) {
                long target = Long.parseLong(tokens[pos++]);
                long value = Long.parseLong(tokens[pos++]);
                Node prev = null;
                Node curr = head;
                long index = 0;
                while (curr != null && index < target) {
                    prev = curr;
                    curr = curr.next;
                    index++;
                }
                Node node = new Node(value, curr);
                if (prev == null) {
                    head = node;
                } else {
                    prev.next = node;
                }
            } else if (op.equals("r")) {
                Node prev = null;
                Node curr = head;
                while (curr != null) {
                    Node next = curr.next;
                    curr.next = prev;
                    prev = curr;
                    curr = next;
                }
                head = prev;
            }
        }
        StringBuilder out = new StringBuilder();
        Node curr = head;
        while (curr != null) {
            if (curr != head) {
                out.append(' ');
            }
            out.append(curr.value);
            curr = curr.next;
        }
        out.append('\n');
        System.out.print(out);
    }
}
