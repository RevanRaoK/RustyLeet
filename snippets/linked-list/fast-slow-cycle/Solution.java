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
        Node[] nodes = new Node[n];
        for (int i = 0; i < n; i++) {
            nodes[i] = new Node(Long.parseLong(tokens[pos++]), null);
        }
        for (int i = 0; i + 1 < n; i++) {
            nodes[i].next = nodes[i + 1];
        }
        int link = pos < tokens.length ? Integer.parseInt(tokens[pos]) : -1;
        if (n > 0 && link >= 0 && link < n) {
            nodes[n - 1].next = nodes[link];
        }
        Node head = n > 0 ? nodes[0] : null;
        Node slow = head;
        Node fast = head;
        boolean found = false;
        while (fast != null && fast.next != null) {
            slow = slow.next;
            fast = fast.next.next;
            if (slow == fast) {
                found = true;
                break;
            }
        }
        if (!found) {
            System.out.print("no cycle\n");
            return;
        }
        slow = head;
        while (slow != fast) {
            slow = slow.next;
            fast = fast.next;
        }
        int entry = 0;
        Node curr = head;
        while (curr != slow) {
            entry++;
            curr = curr.next;
        }
        System.out.print("cycle at " + entry + "\n");
    }
}
