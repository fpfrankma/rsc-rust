import java.io.*;
import java.nio.file.*;
import java.util.*;

/** Writes chat lines and what the original's filter makes of them. They are built from its own word lists. */
public class FilterOracle {
    static final String[] ALIKE = {"a4@^", "b683", "c(<{[", "d)", "e3\u20ac", "f", "g96", "h#", "iy1!|l:;", "j", "k(<{", "l1|i", "m", "n",
        "o0*", "p", "q", "r", "s5z$2", "t7+", "uv", "v", "w", "x", "y", "z25s"};
    static final String[] PAIRS = {"b|3", "b13", "d|)", "fph", "k|<", "k|{", "o()", "o[]", "o{}", "o<>", "u|_", "v\\/", "v|/", "wvv", "x)(", "x}{", "x][",
        "x><", "a/\\", "m|v", "n|\\"};
    static final String[] JOINS = {" ", " ", " ", "", ".", ",", "/", "\\", "-", "(", ")", "@", " dot ", "(dot)", "d0t", " slash ", "*", "**", "&", "'", ". ", " .",
        "//", "|", "_", "3", "55", "!"};
    static final String[] PLAIN = {"hello", "cook", "cook's", "cooks", "seeks", "sheet", "Selling", "rune", "the", "THE", "my", "site", "www", "http", "is", "a", "I",
        "world", "100gp", "1234567890", "255.255.255.0", "1.2.3.000000004", "0000012", "10", "7", "000000007", "Assassin", "scunthorpe", "pass", "class", "grass", "it's", "~", "%", "\u00a3", "xyzzy", "Shield", "hits"};
    static final Random random = new Random(5);

    static <T> T any(T[] from) { return from[random.nextInt(from.length)]; }

    static String word() {
        int kind = random.nextInt(8);
        if (kind < 3) return any(PLAIN);
        char[] word = kind < 6 ? any(WordFilter.badList) : kind == 6 ? any(WordFilter.hostList) : any(WordFilter.tldList);
        int odd = random.nextInt(4);
        StringBuilder out = new StringBuilder();
        if (random.nextInt(6) == 0) out.append((char) ('a' + random.nextInt(26)));
        for (char c : word) {
            String now = String.valueOf(c);
            if (c >= 'a' && c <= 'z' && random.nextInt(4) < odd) {
                now = String.valueOf(ALIKE[c - 'a'].charAt(random.nextInt(ALIKE[c - 'a'].length())));
                String pair = any(PAIRS);
                for (int i = 0; i < 6 && pair.charAt(0) != c; i++) pair = any(PAIRS);
                if (pair.charAt(0) == c) now = pair.substring(1);
            }
            for (int i = random.nextInt(9) == 0 ? random.nextInt(4) : 1; i > 0; i--) out.append(now);
            if (random.nextInt(20) < odd) out.append(any(JOINS));
        }
        if (random.nextInt(6) == 0) out.append((char) ('a' + random.nextInt(26)));
        return random.nextInt(5) == 0 ? out.toString().toUpperCase(Locale.ROOT) : out.toString();
    }

    public static void main(String[] args) throws IOException {
        byte[] archive = Oracle.body(Paths.get(args[0], "filter2.jag"));
        Buffer[] lists = new Buffer[4];
        String[] names = {"fragmentsenc.txt", "badenc.txt", "hostenc.txt", "tldlist.txt"};
        for (int i = 0; i < 4; i++) lists[i] = new Buffer(Utility.loadData(names[i], 0, archive));
        WordFilter.loadFilters(lists[0], lists[1], lists[2], lists[3]);
        List<String> lines = new ArrayList<>();
        for (int i = 0; i < 100000; i++) {
            StringBuilder line = new StringBuilder(word());
            for (int left = random.nextInt(7); left > 0; left--) line.append(any(JOINS)).append(word());
            line.setLength(Math.min(line.length(), 80));
            lines.add(line.toString());
        }
        // The filter only changes the line it is given, so several can run at once.
        String[] results = lines.parallelStream().map(said -> {
            try {
                return said + "\t" + WordFilter.filter(said) + "\n";
            } catch (RuntimeException e) {
                return said + "\t\n";
            }
        }).toArray(String[]::new);
        Files.write(Paths.get(args[1], "filter.txt"), String.join("", results).getBytes("UTF-8"));
    }
}
