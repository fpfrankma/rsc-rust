import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;

/** Drives the original drawing and model classes with repeatable random calls and records the results. */
public class RenderOracle {
    static final int W = 200, H = 150, CAPTURES = 200;
    static final String[] MEDIA = {"inv1", "inv2", "bubble", "runescape", "splat", "icon", "hbar", "hbar2", "compass",
        "buttons", "scrollbar", "corners", "arrows", "projectile", "objects1"};
    static final int[] FRAMES = {1, 6, 1, 1, 3, 8, 1, 1, 1, 2, 2, 4, 2, 7, 30};
    static final String[] FONTS = {"h11p", "h12b", "h12p", "h13b", "h14b", "h16b", "h20b", "h24b"};
    static final String[] WORDS = {"Hello", " ", "@red@", "@Yel@", "~050~", "Attack (level-3)", "%", "@", "\u00a35", "~",
        "wait...", "@zzz@", "Welcome to RuneScape Classic", "\\|?", "~9x9~", " to the ", "@bla@"};
    static long state;
    static Path cache;

    static int r(int lo, int hi) {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return lo + (int) ((state >>> 33) % (hi - lo));
    }

    static byte[] body(String name) throws IOException {
        return Oracle.body(cache.resolve(name));
    }

    static long add(long hash, int value) {
        return (hash ^ (value & 0xffffffffL)) * 0x100000001b3L;
    }

    static long hash(int[] values) {
        long hash = 0xcbf29ce484222325L;
        if (values != null) for (int value : values) hash = add(hash, value);
        return hash;
    }

    public static void main(String[] args) throws Exception {
        cache = Paths.get(args[0]);
        Path out = Paths.get(args[1]);
        GameData.loadData(body("config85.jag"), true);
        try (PrintWriter w = Oracle.writer(out.resolve("sprites.txt"))) { sprites(w); }
        // The original prints every exception it swallows, so mute it, but not our own failures.
        PrintStream console = System.err;
        System.setOut(new PrintStream(OutputStream.nullOutputStream()));
        System.setErr(new PrintStream(OutputStream.nullOutputStream()));
        try {
            try (PrintWriter w = Oracle.writer(out.resolve("surface.txt"))) { surface(w); }
            try (PrintWriter w = Oracle.writer(out.resolve("models.txt"))) { models(w); }
            try (PrintWriter w = Oracle.writer(out.resolve("world.txt"))) { WorldOracle.run(w); }
        } catch (Throwable e) {
            e.printStackTrace(console);
            System.exit(1);
        }
    }

    static void sprite(PrintWriter w, Surface s, String name, byte[] data, byte[] index, int frames) {
        if (data == null) {
            w.print(name + " missing\n");
            return;
        }
        s.parseSprite(0, data, index, frames);
        for (int i = 0; i < frames; i++) {
            long hash = 0xcbf29ce484222325L;
            for (byte b : s.spriteColoursUsed[i]) hash = add(hash, b & 0xff);
            w.print(name + " " + i + " " + s.spriteWidth[i] + " " + s.spriteHeight[i] + " " + s.spriteTranslateX[i] + " "
                + s.spriteTranslateY[i] + " " + s.spriteWidthFull[i] + " " + s.spriteHeightFull[i] + " "
                + s.spriteTranslate[i] + " " + Long.toHexString(hash) + " " + Long.toHexString(hash(s.spriteColourList[i])) + "\n");
        }
    }

    static void sprites(PrintWriter w) throws IOException {
        Surface s = new Surface(1, 1, 40, null);
        byte[] media = body("media58.jag"), index = Utility.loadData("index.dat", 0, media);
        for (int i = 0; i < 14; i++) sprite(w, s, MEDIA[i], Utility.loadData(MEDIA[i] + ".dat", 0, media), index, FRAMES[i]);
        for (int left = GameData.itemSpriteCount, j = 1; left > 0; left -= 30, j++)
            sprite(w, s, "objects" + j, Utility.loadData("objects" + j + ".dat", 0, media), index, Math.min(left, 30));
        byte[] textures = body("textures17.jag");
        index = Utility.loadData("index.dat", 0, textures);
        for (int i = 0; i < GameData.textureCount; i++)
            for (String name : new String[] {GameData.textureName[i], GameData.textureSubtypeName[i]})
                if (name.length() > 0) sprite(w, s, name, Utility.loadData(name + ".dat", 0, textures), index, 1);
        for (String file : new String[] {"entity24.jag", "entity24.mem"}) {
            byte[] entity = body(file);
            index = Utility.loadData("index.dat", 0, entity);
            for (int i = 0; i < GameData.animationCount; i++) {
                String name = GameData.animationName[i];
                sprite(w, s, name, Utility.loadData(name + ".dat", 0, entity), index, 15);
                if (GameData.animationHasA[i] == 1) sprite(w, s, name + "a", Utility.loadData(name + "a.dat", 0, entity), index, 3);
                if (GameData.animationHasF[i] == 1) sprite(w, s, name + "f", Utility.loadData(name + "f.dat", 0, entity), index, 9);
            }
        }
    }

    static String text() {
        StringBuilder text = new StringBuilder();
        for (int n = r(1, 9); n > 0; n--) text.append(WORDS[r(0, WORDS.length)]);
        return text.toString();
    }

    static void surface(PrintWriter w) throws IOException {
        state = 204;
        Surface s = new Surface(W, H, 300, null);
        byte[] media = body("media58.jag"), index = Utility.loadData("index.dat", 0, media), fonts = body("fonts1.jag");
        for (int i = 0; i < 8; i++) Surface.createFont(Utility.loadData(FONTS[i] + ".jf", 0, fonts), i);
        int count = 0;
        for (int i = 0; i < MEDIA.length; count += FRAMES[i++])
            s.parseSprite(count, Utility.loadData(MEDIA[i] + ".dat", 0, media), index, FRAMES[i]);
        for (int i = 0; i < count; i += 2) s.loadSprite(i);
        for (int i = 0; i < 8; i++) s.drawSprite(CAPTURES + i, i, i, 40, 30);
        for (int step = 0; step < 40000; step++) {
            int[] before = s.pixels.clone();
            int op = r(0, 28);
            int id = r(0, 5) == 0 ? CAPTURES + r(0, 8) : r(0, count);
            String result;
            try {
                draw(s, op, id);
                result = Long.toHexString(hash(s.pixels));
            } catch (RuntimeException e) {
                System.arraycopy(before, 0, s.pixels, 0, before.length);
                result = "threw";
            }
            w.print(op + " " + result + "\n");
        }
    }

    static int x() { return r(-40, W + 20); }
    static int y() { return r(-40, H + 20); }
    static int size() { return r(0, 90); }
    static int colour() { return r(0, 0x1000000); }
    static int alpha() { return r(0, 257); }

    /** Capturing over a palette sprite leaves the old palette behind, where loadSprite would find it. */
    static int fresh(Surface s) {
        int id = CAPTURES + r(0, 8);
        s.spriteColoursUsed[id] = null;
        return id;
    }

    static void draw(Surface s, int op, int id) {
        switch (op) {
            case 0: s.setBounds(r(-20, W / 2), r(-20, H / 2), r(W / 2, W + 20), r(H / 2, H + 20)); break;
            case 1: s.resetBounds(); break;
            case 2: s.drawCircle(x(), y(), size(), colour(), alpha()); break;
            case 3: s.drawBoxAlpha(x(), y(), size(), size(), colour(), alpha()); break;
            case 4: s.drawGradient(x(), y(), size(), size(), colour(), colour()); break;
            case 5: s.drawBox(x(), y(), size(), size(), colour()); break;
            case 6: s.drawBoxEdge(x(), y(), size(), size(), colour()); break;
            case 7: s.drawLineHoriz(x(), y(), size(), colour()); break;
            case 8: s.drawLineVert(x(), y(), size(), colour()); break;
            case 9: s.setPixel(x(), y(), colour()); break;
            case 10: s.fade2black(); break;
            case 11: s.drawLineAlpha(r(0, 4), r(0, 4), r(0, W - 30), r(0, H - 30), r(0, 30), r(0, 30)); break;
            case 12: s.drawSprite(x(), y(), id); break;
            case 13: s.drawSpriteAlpha(x(), y(), id, alpha()); break;
            case 14: s.spriteClipping(x(), y(), size(), size(), id); break;
            case 15: s.drawActionBubble(x(), y(), size(), size(), id, alpha()); break;
            case 16: s.spriteClipping(x(), y(), size(), size(), id, colour()); break;
            case 17: case 18:
                s.spriteClipping(x(), y(), size(), size(), id, r(0, 3) * colour() & 0xffffff,
                    op == 17 ? 0 : colour(), r(-40, 40), r(0, 2) == 0);
                break;
            case 19: case 20: s.drawMinimapSprite(x(), y(), id, r(0, 256), r(64, 300)); break;
            case 21: s.drawstring(text(), x(), y(), r(0, 8), colour()); break;
            case 22: s.drawStringCenter(text(), x(), y(), r(0, 8), colour()); break;
            case 23: s.centrepara(text(), x(), y(), r(0, 8), colour(), r(20, 200)); break;
            case 24: s.interlace = r(0, 3) == 0; s.loggedIn = r(0, 2) == 0; break;
            case 25: s.drawSprite(fresh(s), r(0, 100), r(0, 80), r(1, 100), r(1, 70)); break;
            case 26: s.drawSpriteMinimap(fresh(s), r(0, 100), r(0, 80), r(1, 100), r(1, 70)); break;
            case 27:
                if (r(0, 4) == 0) s.blackScreen();
                else if (r(0, 2) == 0) s.drawWorld(CAPTURES + r(0, 8));
                else s.loadSprite(CAPTURES + r(0, 8));
                break;
        }
    }

    static void models(PrintWriter w) throws IOException {
        state = 177;
        byte[] archive = body("models36.jag");
        for (int i = 0; i < GameData.modelCount; i++) {
            byte[] data = Utility.loadData(GameData.modelName[i] + ".ob3", 0, archive);
            if (data == null) {
                w.print(GameData.modelName[i] + " missing\n");
                continue;
            }
            GameModel m = new GameModel(data, 0, true);
            boolean plain = true; // the original cannot plain-copy a model made with options
            for (int step = 0; step < 8; step++) {
                int op = r(0, 9);
                if (op == 6 && !plain) op = 8;
                plain &= op != 7;
                m = change(m, op);
                boolean wide = r(0, 4) != 0;
                int near = wide ? 1000000 : r(-300, 300), far = wide ? -1000000 : near - 200;
                Scene.frustumNearZ = Scene.frustumMinX = Scene.furstumMinY = near;
                Scene.furstumFarZ = Scene.frustumMaxX = Scene.furstumMaxY = far;
                m.project(r(-2000, 2000), r(-2000, 2000), r(-2000, 2000), r(0, 1024), r(0, 1024), r(0, 1024), r(8, 10), 5);
                w.print(GameData.modelName[i] + " " + op + " " + m.visible + " " + Long.toHexString(hash(m)) + "\n");
            }
        }
    }

    static GameModel change(GameModel m, int op) {
        switch (op) {
            case 0: m.rotate(r(0, 256), r(0, 256), r(0, 256)); break;
            case 1: m.orient(r(0, 256), r(0, 256), r(0, 256)); break;
            case 2: m.translate(r(-500, 500), r(-500, 500), r(-500, 500)); break;
            case 3: m.place(r(-500, 500), r(-500, 500), r(-500, 500)); break;
            case 4: m.setLight(r(0, 2) == 0, r(0, 64), r(0, 64), r(10, 60), r(-60, 60), r(-60, 60)); break;
            case 5: m.setLight(r(0, 64), r(0, 64), r(10, 60), r(-60, 60), r(-60, 60)); break;
            case 6: return m.copy();
            case 7: return m.copy(r(0, 2) == 0, r(0, 2) == 0, r(0, 2) == 0, r(0, 2) == 0);
            case 8: m.commit(); break;
        }
        return m;
    }

    static long hash(GameModel m) {
        long h = 0xcbf29ce484222325L;
        for (int v : new int[] {m.numVertices, m.numFaces, m.x1, m.y1, m.z1, m.x2, m.y2, m.z2, m.lightDiffuse, m.lightAmbience})
            h = add(h, v);
        for (int v = 0; v < m.numVertices; v++)
            for (int[] part : new int[][] {m.vertexX, m.vertexY, m.vertexZ, m.vertexTransformedX, m.vertexTransformedY,
                m.vertexTransformedZ, m.projectVertexX, m.projectVertexY, m.projectVertexZ, m.vertexViewX, m.vertexViewY,
                m.vertexIntensity}) h = add(h, part[v]);
        for (int f = 0; f < m.numFaces; f++) {
            for (int v : m.faceVertices[f]) h = add(h, v);
            for (int[] part : new int[][] {m.faceFillFront, m.faceFillBack, m.faceIntensity, m.normalScale, m.normalMagnitude,
                m.faceNormalX, m.faceNormalY, m.faceNormalZ}) h = add(h, part == null ? 0 : part[f]);
        }
        return h;
    }
}
