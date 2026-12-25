import java.io.IOException;
import java.io.PrintWriter;
import java.math.BigInteger;
import java.nio.charset.StandardCharsets;

/** Writes what the original does to random protocol input. `rsc-proto/tests/oracle.rs` makes the same calls. */
public class ProtoOracle {
    static long state = 77;

    static int r(int lo, int hi) {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return lo + (int) ((state >>> 33) % (hi - lo));
    }

    static byte[] bytes(int len) {
        byte[] out = new byte[len];
        for (int i = 0; i < len; i++)
            out[i] = (byte) r(0, 256);
        return out;
    }

    static String text(int len) {
        String letters = " etaoihnsrdlumwcyfgpbvkxjqzETAOIN0123456789!?.,:;()-&*\\'@#+=\u00a3$%\"[]~^{";
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < len; i++)
            out.append(letters.charAt(r(0, letters.length())));
        return out.toString();
    }

    static String hex(byte[] data, int from, int to) {
        StringBuilder out = new StringBuilder();
        for (int i = from; i < to; i++)
            out.append(String.format("%02x", data[i]));
        return out.toString();
    }

    /** A stream over bytes in memory. */
    static class Pipe extends Packet {
        byte[] in = new byte[0];
        int at;

        public int availableStream() {
            return in.length - at;
        }

        public int readStream() {
            return in[at++] & 0xff;
        }

        public void readStreamBytes(int len, int offset, byte[] out) {
            System.arraycopy(in, at, out, offset, len);
            at += len;
        }
    }

    static BigInteger number(int bits) {
        return new BigInteger(1, bytes(bits / 8)).setBit(bits - 1).setBit(0);
    }

    public static void main(String[] args) throws IOException {
        try (PrintWriter out = new PrintWriter(args[0] + "/proto.txt", StandardCharsets.UTF_8)) {
            for (int i = 0; i < 40; i++) {
                ISAAC isaac = new ISAAC(new int[]{r(0, 1 << 30), r(0, 1 << 30), -r(0, 1 << 30), r(0, 1 << 30)});
                int hash = 0;
                for (int k = 0; k < 2000; k++)
                    hash = hash * 31 + isaac.getNextValue();
                out.println("isaac " + hash);
            }
            for (int i = 0; i < 4000; i++) {
                String name = text(r(0, 18));
                long hash = Utility.username2hash(name);
                out.println("name " + hash + " " + Utility.hash2username(hash) + "|" + Utility.formatAuthString(name, 20) + "|");
                long any = ((long) r(0, 1 << 30) << 32) + r(0, 1 << 30);
                out.println("hash " + Utility.hash2username(any) + "|");
                int len = ChatMessage.scramble(text(r(0, 100)));
                byte[] packed = ChatMessage.scrambledbytes.clone();
                out.println("chat " + hex(packed, 0, len) + " " + ChatMessage.descramble(packed, 0, len));
                byte[] noise = bytes(r(0, 40));
                out.println("noise " + ChatMessage.descramble(noise, 0, noise.length));
                byte[] data = bytes(24);
                int from = r(0, 150), bits = r(1, 24);
                out.println("bits " + Utility.getBitMask(data, from, bits));
                data[0] = (byte) r(0, 256);
                out.println("count " + Utility.getUnsignedInt2(data, 0));
            }
            for (int i = 0; i < 400; i++) {
                Pipe pipe = new Pipe();
                pipe.isaacOutgoing = new ISAAC(new int[]{r(0, 1000), 2, 3, 4});
                int count = r(1, 6);
                StringBuilder read = new StringBuilder();
                for (int k = 0; k < count; k++) {
                    pipe.newPacket(r(0, 256));
                    byte[] body = bytes(r(0, 3) == 0 ? r(140, 700) : r(0, 30));
                    pipe.putBytes(body, 0, body.length);
                    pipe.sendPacket();
                }
                byte[] sent = pipe.packetData;
                out.println("frame " + hex(sent, 0, pipe.packetStart));
                pipe.in = java.util.Arrays.copyOf(sent, pipe.packetStart);
                byte[] buffer = new byte[5000];
                for (int len; (len = pipe.readPacket(buffer)) > 0; )
                    read.append(' ').append(hex(buffer, 0, len));
                out.println("read" + read);
            }
            for (int i = 0; i < 60; i++) {
                BigInteger modulus = number(512), exponent = number(r(1, 9) * 8);
                Buffer buffer = new Buffer(new byte[200]);
                buffer.putByte(10);
                byte[] body = bytes(r(1, 62));
                buffer.putBytes(body, 0, body.length);
                buffer.encrypt(exponent, modulus);
                out.println("rsa " + modulus + " " + exponent + " " + hex(buffer.buffer, 0, buffer.offset));
            }
        }
    }
}
