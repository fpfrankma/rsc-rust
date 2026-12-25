import java.io.*;
import java.lang.reflect.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;

/** Runs the original client classes and writes what they produce, for the Rust tests to match. */
public class Oracle {
    static final String[] FIELDS = {
        "itemName", "itemDescription", "itemCommand", "itemPicture", "itemBasePrice", "itemStackable", "itemUnused",
        "itemWearable", "itemMask", "itemSpecial", "itemMembers", "npcName", "npcDescription", "npcCommand",
        "npcAttack", "npcStrength", "npcHits", "npcDefense", "npcAttackable", "npcSprite", "npcColourHair",
        "npcColourTop", "npcColorBottom", "npcColourSkin", "npcWidth", "npcHeight", "npcWalkModel",
        "npcCombatModel", "npcCombatAnimation", "textureName", "textureSubtypeName", "animationName",
        "animationCharacterColour", "animationSomething", "animationHasA", "animationHasF", "animationNumber",
        "objectName", "objectDescription", "objectCommand1", "objectCommand2", "objectModelIndex", "objectWidth",
        "objectHeight", "objectType", "objectElevation", "wallObjectName", "wallObjectDescription",
        "wallObjectCommand1", "wallObjectCommand2", "wallObjectHeight", "wallObjectTextureFront",
        "wallObjectTextureBack", "wallObjectAdjacent", "wallObjectInvisible", "roofHeight", "roofNumVertices",
        "tileDecoration", "tileType", "tileAdjacent", "spellName", "spellDescription", "spellLevel",
        "spellRunesRequired", "spellType", "spellRunesId", "spellRunesCount", "prayerName", "prayerDescription",
        "prayerLevel", "prayerDrain", "modelName", "itemSpriteCount", "projectileSprite"
    };

    public static void main(String[] args) throws Exception {
        Path cache = Paths.get(args[0]), out = Paths.get(args[1]);
        boolean members = args[2].equals("members");
        Files.createDirectories(out);
        if (members) {
            File[] files = cache.toFile().listFiles((dir, name) -> name.endsWith(".jag") || name.endsWith(".mem"));
            for (File file : files) archive(file.toPath(), out);
        }
        definitions(cache, out.resolve("defs-" + args[2] + ".txt"));
    }

    static byte[] body(Path path) throws IOException {
        byte[] file = Files.readAllBytes(path);
        int size = u24(file, 0), packed = u24(file, 3);
        byte[] raw = java.util.Arrays.copyOfRange(file, 6, 6 + packed);
        if (size == packed) return raw;
        byte[] unpacked = new byte[size];
        BZLib.decompress(unpacked, size, raw, packed, 0);
        return unpacked;
    }

    static int u24(byte[] b, int i) {
        return (b[i] & 0xff) << 16 | (b[i + 1] & 0xff) << 8 | b[i + 2] & 0xff;
    }

    /** One text line per entry, then every entry's unpacked bytes back to back in a .bin file. */
    static void archive(Path path, Path out) throws IOException {
        byte[] data = body(path);
        String name = path.getFileName().toString();
        int count = Utility.getUnsignedShort(data, 0), offset = 2 + count * 10;
        try (PrintWriter table = writer(out.resolve(name + ".txt"));
             OutputStream files = new BufferedOutputStream(Files.newOutputStream(out.resolve(name + ".bin")))) {
            for (int i = 0; i < count; i++) {
                int row = 2 + i * 10, size = u24(data, row + 4), packed = u24(data, row + 7);
                byte[] file = new byte[size];
                if (size == packed) System.arraycopy(data, offset, file, 0, size);
                else BZLib.decompress(file, size, data, packed, offset);
                table.print(Integer.toUnsignedString(Utility.getUnsignedInt(data, row)) + " " + size + " " + offset + "\n");
                files.write(file);
                offset += packed;
            }
        }
    }

    static void definitions(Path cache, Path out) throws Exception {
        GameData.loadData(body(cache.resolve("config85.jag")), out.toString().contains("defs-members"));
        try (PrintWriter w = writer(out)) {
            for (String name : FIELDS) {
                Field field = GameData.class.getDeclaredField(name);
                Object value = field.get(null);
                if (!field.getType().isArray()) {
                    w.print(name + "=" + value + "\n");
                    continue;
                }
                int length = name.equals("modelName") ? GameData.modelCount : Array.getLength(value);
                for (int i = 0; i < length; i++) {
                    Object item = Array.get(value, i);
                    if (item instanceof int[]) item = java.util.Arrays.toString((int[]) item);
                    w.print(name + "[" + i + "]=" + item + "\n");
                }
            }
        }
    }

    static PrintWriter writer(Path path) throws IOException {
        return new PrintWriter(Files.newBufferedWriter(path, StandardCharsets.UTF_8));
    }
}
