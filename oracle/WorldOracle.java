import java.io.*;
import java.lang.reflect.Field;
import java.util.Random;

/** Loads every region of the original map, draws it from random angles and records the results. */
class WorldOracle extends RenderOracle {
    static final int W = 512, H = 334, SCRATCH = 1000, MINIMAP = 1099;
    static final String[] ANIMATED = {"torcha2", "torcha3", "torcha4", "skulltorcha2", "skulltorcha3", "skulltorcha4",
        "firea2", "firea3", "fireplacea2", "fireplacea3", "firespell2", "firespell3", "lightning2", "lightning3",
        "clawspell2", "clawspell3", "clawspell4", "clawspell5", "spellcharge2", "spellcharge3"};
    static long calls;

    /** Records what the scene asks for and draws a plain sprite in its place. */
    static class Recorder extends Surface {
        Recorder() { super(W, H + 12, 1100, null); }

        public void spriteClipping(int x, int y, int w, int h, int id, int tx, int ty) {
            for (int v : new int[] {x, y, w, h, id, tx, ty}) calls = add(calls, v);
            spriteClipping(x, y, w, h, id);
        }
    }

    static Random mathRandom() throws Exception {
        Math.random();
        Field field = Class.forName("java.lang.Math$RandomNumberGeneratorHolder").getDeclaredField("randomNumberGenerator");
        field.setAccessible(true);
        return (Random) field.get(null);
    }

    static void run(PrintWriter w) throws Exception {
        Random random = mathRandom();
        Surface s = new Recorder();
        byte[] media = body("media58.jag"), index = Utility.loadData("index.dat", 0, media);
        s.parseSprite(0, Utility.loadData("objects1.dat", 0, media), index, 30);
        Scene scene = new Scene(s, 15000, 15000, 1000);
        scene.setBounds(W / 2, H / 2, W / 2, H / 2, W, 9);
        textures(s, scene);
        w.print("textures " + textureHash(scene) + "\n");
        spans(w, scene);
        state = 63;
        GameModel[] models = models();
        World world = new World(scene, s);
        world.baseMediaSprite = MINIMAP + 1;
        world.mapPack = body("maps63.jag");
        world.memberMapPack = body("maps63.mem");
        world.landscapePack = body("land63.jag");
        world.memberLandscapePack = body("land63.mem");
        for (int floor = 0; floor < 4; floor++)
            for (int x = 44; x < 72; x++)
                for (int y = 34; y < 60; y++) {
                    String name = "m" + floor + x / 10 + x % 10 + y / 10 + y % 10 + ".dat";
                    if (Utility.getDataFileOffset(name, world.mapPack) == 0
                        && Utility.getDataFileOffset(name, world.memberMapPack) == 0) continue;
                    random.setSeed(x * 1000 + y * 10 + floor);
                    world.loadSection(x * 48 + r(-24, 24), y * 48 + r(-24, 24), floor);
                    w.print(name + " load " + hash(world, scene) + "\n");
                    region(w, name, world, scene, s, models);
                }
    }

    static void textures(Surface s, Scene scene) throws IOException {
        byte[] archive = body("textures17.jag"), index = Utility.loadData("index.dat", 0, archive);
        int count = GameData.textureCount;
        // The game keeps only 18 textures ready at once and rebuilds the rest. Give it room for all.
        scene.allocateTextures(count, count, count);
        for (int i = 0; i < count; i++) {
            s.parseSprite(SCRATCH, Utility.loadData(GameData.textureName[i] + ".dat", 0, archive), index, 1);
            s.drawBox(0, 0, 128, 128, 0xff00ff);
            s.drawSprite(0, 0, SCRATCH);
            int wh = s.spriteWidthFull[SCRATCH];
            String sub = GameData.textureSubtypeName[i];
            if (sub != null && sub.length() > 0) {
                s.parseSprite(SCRATCH, Utility.loadData(sub + ".dat", 0, archive), index, 1);
                s.drawSprite(0, 0, SCRATCH);
            }
            int id = SCRATCH + 1 + i;
            s.drawSprite(id, 0, 0, wh, wh);
            for (int j = 0; j < wh * wh; j++) if (s.surfacePixels[id][j] == 65280) s.surfacePixels[id][j] = 0xff00ff;
            s.drawWorld(id);
            scene.defineTexture(i, s.spriteColoursUsed[id], s.spriteColourList[id], wh / 64 - 1);
        }
    }

    static String textureHash(Scene scene) {
        long h = 0xcbf29ce484222325L;
        for (int i = 0; i < scene.textureCount; i++) {
            h = add(h, scene.textureDimension[i]);
            h = add(h, scene.textureBackTransparent[i] ? 1 : 0);
            for (int pixel : scene.texturePixels[i]) h = add(h, pixel);
        }
        return Long.toHexString(h);
    }

    /** Calls the row fillers directly, with depths that pass through zero. */
    static void spans(PrintWriter w, Scene scene) throws Exception {
        state = 99;
        Class<?> I = int.class, A = int[].class;
        java.lang.reflect.Method[] solid = new java.lang.reflect.Method[2], blend = new java.lang.reflect.Method[2], gaps = new java.lang.reflect.Method[2];
        for (int i = 0; i < 2; i++) {
            String end = i == 0 ? "2" : "";
            solid[i] = Scene.class.getDeclaredMethod("textureScanline" + end, A, A, I, I, I, I, I, I, I, I, I, I, I, I);
            blend[i] = Scene.class.getDeclaredMethod("textureTranslucentScanline" + end, A, A, I, I, I, I, I, I, I, I, I, I, I, I);
            gaps[i] = Scene.class.getDeclaredMethod("textureBackTranslucentScanline" + end, A, I, I, I, A, I, I, I, I, I, I, I, I, I, I);
            solid[i].setAccessible(true);
            blend[i].setAccessible(true);
            gaps[i].setAccessible(true);
        }
        int[] raster = new int[600];
        for (int i = 0; i < 600; i++) raster[i] = r(0, 0x1000000);
        for (int step = 0; step < 20000; step++) {
            int id = r(0, scene.textureCount), wide = scene.textureDimension[id], range = r(0, 2) == 0 ? 4 : 4000;
            int u = r(-100000, 1000000), v = r(-100000, 1000000), z = r(-range, range);
            int du = r(-90000, 90000), dv = r(-90000, 90000), dz = r(0, 3) == 0 ? -z / r(1, 4) : r(-range, range);
            int len = r(-2, 90), at = r(0, 500), shade = r(-5000, 256 << (wide == 1 ? 17 : 14)), ds = r(-9000, 9000);
            int[] texture = scene.texturePixels[id];
            int given = wide == 1 ? ds << 2 : ds;
            if (r(0, 3) == 0) blend[wide].invoke(null, raster, texture, 0, 0, u, v, z, du, dv, dz, len, at, shade, given);
            else if (scene.textureBackTransparent[id]) gaps[wide].invoke(null, raster, 0, 0, 0, texture, u, v, z, du, dv, dz, len, at, shade, ds);
            else solid[wide].invoke(null, raster, texture, 0, 0, u, v, z, du, dv, dz, len, at, shade, given);
            if (step % 10 == 9) w.print("spans " + Long.toHexString(hash(raster)) + "\n");
        }
    }

    static GameModel[] models() throws IOException {
        for (String name : ANIMATED) GameData.getModelIndex(name);
        byte[] archive = body("models36.jag");
        GameModel[] models = new GameModel[GameData.modelCount];
        for (int i = 0; i < models.length; i++) {
            int at = Utility.getDataFileOffset(GameData.modelName[i] + ".ob3", archive);
            models[i] = at != 0 ? new GameModel(archive, at, true) : new GameModel(1, 1);
            models[i].transparent = GameData.modelName[i].equals("giantcrystal");
        }
        return models;
    }

    static String hash(World world, Scene scene) {
        long h = 0xcbf29ce484222325L;
        for (int x = 0; x < 96; x++)
            for (int y = 0; y < 96; y++) {
                h = add(h, world.objectAdjacency[x][y]);
                h = add(h, world.terrainHeightLocal[x][y]);
            }
        for (int pixel : world.surface.surfacePixels[MINIMAP]) h = add(h, pixel);
        long m = 0xcbf29ce484222325L;
        for (int i = 0; i < scene.modelCount; i++) {
            GameModel model = scene.models[i];
            m = add(m, (int) hash(model));
            for (int v = 0; v < model.numVertices; v++) m = add(m, model.vertexAmbience[v]);
            for (int f = 0; f < model.numFaces; f++) m = add(m, model.faceTag == null ? 0 : model.faceTag[f]);
        }
        return scene.modelCount + " " + Long.toHexString(h) + " " + Long.toHexString(m);
    }

    static void region(PrintWriter w, String name, World world, Scene scene, Surface s, GameModel[] models) {
        long h = 0xcbf29ce484222325L;
        for (int i = 0; i < 40; i++) h = add(h, world.getElevation(r(-200, 96 * 128 + 200), r(-200, 96 * 128 + 200)));
        if (r(0, 3) == 0) world.addModels(models);
        // Objects and doors, then taking some away again.
        for (int i = 0; i < 30; i++) {
            int x = r(-2, 90), y = r(-2, 90), id = r(0, GameData.objectCount), wall = r(0, GameData.wallObjectCount), side = r(0, 4);
            switch (r(0, 4)) {
                case 0: world.removeObject2(x, y, id); break;
                case 1: world.removeObject(x, y, id); break;
                case 2: world.setObjectAdjacency(x, y, side, wall); break;
                case 3: world.removeWallObject(x, y, side, wall); break;
            }
        }
        int[] pathX = new int[8000], pathY = new int[8000];
        for (int i = 0; i < 6; i++) {
            int x = r(0, 95), y = r(0, 95);
            int steps = world.route(r(0, 96), r(0, 96), x, y, x + r(0, 2), y + r(0, 2), pathX, pathY, r(0, 2) == 0);
            h = add(h, steps);
            for (int j = 0; j < steps; j++) h = add(add(h, pathX[j]), pathY[j]);
        }
        w.print(name + " use " + Long.toHexString(h) + " " + hash(world, scene) + "\n");

        for (int view = 0; view < 4; view++) {
            int sprites = r(0, 60);
            int x = r(20, 76) * 128 + 64, y = r(20, 76) * 128 + 64;
            for (int i = 0; i < sprites; i++) {
                int sx = x + r(-1500, 1500), sy = y + r(-1500, 1500);
                int id = scene.addSprite(r(0, 30), sx, -world.getElevation(sx, sy), sy, r(30, 200), r(30, 250), i);
                if (r(0, 5) == 0) scene.setLocalPlayer(id);
                if (r(0, 5) == 0) scene.setSpriteTranslateX(id, r(-30, 31));
            }
            boolean far = r(0, 3) == 0;
            scene.clipFar3d = scene.clipFar2d = far ? 4100 : 2400;
            scene.fogZFalloff = r(0, 4) == 0 ? r(1, 20) : 1;
            scene.fogZDistance = scene.clipFar3d - r(100, 1000);
            scene.wideBand = r(0, 3) == 0;
            s.interlace = r(0, 4) == 0;
            for (int i = 0; i < 20; i++) {
                GameModel model = scene.models[r(0, scene.modelCount)];
                model.transparent = r(0, 3) == 0;
                model.textureTranslucent = r(0, 3) == 0;
            }
            if (r(0, 4) == 0) scene.setLight(r(30, 60), r(30, 60), r(-60, 60), r(-60, 60), r(-60, 60));
            if (r(0, 4) == 0) scene.setLight(r(-60, 60), r(-60, 60), r(-60, 60));
            if (r(0, 2) == 0) scene.doSOemthingWithTheFuckinFountainFuck(17);
            // Mostly the game's own camera, sometimes a wild one that ends up inside walls.
            boolean wild = r(0, 3) == 0;
            int pitch = wild ? r(0, 1024) : 912, roll = wild ? r(0, 1024) : 0;
            scene.setCamera(x, -world.getElevation(x, y), y, pitch, r(0, 1024), roll, wild ? r(0, 1500) : r(1000, 4000));
            scene.setMouseLoc(r(0, W), r(0, H));
            s.blackScreen();
            calls = 0xcbf29ce484222325L;
            String result;
            try {
                scene.render();
                long picks = 0xcbf29ce484222325L;
                for (int i = 0; i < scene.getMousePickedCount(); i++) {
                    GameModel model = scene.getMousePickedModels()[i];
                    int at = scene.modelCount;
                    for (int j = 0; j < scene.modelCount; j++) if (scene.models[j] == model) at = j;
                    picks = add(add(picks, at), scene.getMousePickedFaces()[i]);
                }
                result = scene.getMousePickedCount() + " " + Long.toHexString(picks) + " " + Long.toHexString(calls) + " "
                    + Long.toHexString(hash(s.pixels));
            } catch (RuntimeException e) {
                result = "threw " + e;
            }
            w.print(name + " view " + result + "\n");
            scene.reduceSprites(sprites);
        }
    }
}
