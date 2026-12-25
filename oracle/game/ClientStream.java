import java.io.IOException;

/** Stands in for the original's socket. The script decides what arrives. */
public class ClientStream extends Packet {
    java.util.ArrayDeque<Integer> in = new java.util.ArrayDeque<>();
    boolean broken;

    public int readStream() throws IOException {
        if (in.isEmpty()) throw new IOException("EOF");
        return in.poll();
    }

    public int availableStream() throws IOException {
        if (in.isEmpty() && broken) throw new IOException("EOF");
        return in.size();
    }

    public void readStreamBytes(int len, int off, byte[] to) throws IOException {
        for (int i = 0; i < len; i++) to[off + i] = (byte) readStream();
    }

    public void writeStreamBytes(byte[] from, int off, int len) {
        GameOracle.sent(from, off, len);
    }
}
