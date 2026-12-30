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
        int k = Integer.parseInt(tokens[pos]);
        if (k > 1) {
            int length = 0;
            for (Node scan = head; scan != null; scan = scan.next) {
                length++;
            }
            Node dummy = new Node(0, head);
            Node groupPrev = dummy;
            int remaining = length;
            while (remaining >= k) {
                Node first = groupPrev.next;
                Node prev = null;
                Node curr = first;
                for (int count = 0; count < k; count++) {
                    Node next = curr.next;
                    curr.next = prev;
                    prev = curr;
                    curr = next;
                }
                groupPrev.next = prev;
                first.next = curr;
                groupPrev = first;
                remaining -= k;
            }
            head = dummy.next;
        }
        StringBuilder out = new StringBuilder();
        for (Node curr = head; curr != null; curr = curr.next) {
            if (curr != head) {
                out.append(' ');
            }
            out.append(curr.value);
        }
        out.append('\n');
        System.out.print(out);
    }
}
