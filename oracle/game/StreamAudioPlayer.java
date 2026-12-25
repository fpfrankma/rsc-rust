/** Stands in for the original's sound card. */
public class StreamAudioPlayer {
    public void stopPlayer() {}

    public void writeStream(byte[] from, int off, int len) {
        if (len > 0) GameOracle.results.add("a " + Long.toHexString(GameOracle.hash(from, off, len)));
    }
}
