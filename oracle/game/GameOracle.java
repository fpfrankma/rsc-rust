import java.io.*;
import java.lang.reflect.Field;
import java.util.*;
import opcode.*;

/**
 * Plays the original client with made-up packets and input. Writes down everything that went in and what came out, so
 * that the Rust client can be given the same. Looks at the game's state to find things worth clicking.
 *
 * Lines: m, d, u, g mouse (move, down, up, drag); k, K key (down, up); p packet; L login answer; x connection breaks;
 * z spell and item to have chosen; t tick, then a sounds and s packets sent; f frame.
 */
class GameOracle extends mudclient {
    static final String[] WORDS = {"hello", "sell", "the", "dragon", "@red@", "50", "a", "gp", "what?", "trade me", "lol!",
        "@yel@", "@ran@", "wait...", "rune", "www.example.com", "k", "fuck", "%", "ok,", "zezima's", "f.u.c.k", "fvck", "sh1t", "(o)", "b!tch", "dot com",
        "www . site , com / page", "www(dot)a(dot)net", "12345678901", "#*", "it's", "\\/", "a.co.uk/b/c", "f*ck", "slash com"};
    static final int[][] PLACES = {{122, 647, 0}, {216, 744, 0}, {133, 508, 0}, {320, 490, 0}, {220, 440, 0}, {102, 300, 0},
        {270, 380, 0}, {590, 750, 0}, {145, 215, 0}, {125, 1594, 1}, {132, 2400, 2}, {270, 3380, 3}, {120, 3475, 3},
        {500, 455, 0}, {440, 680, 0}};
    static long clock, seed;
    static Random random, shading = new Random(1);
    static PrintWriter out;
    static GameOracle game;
    static List<String> results = new ArrayList<>();
    static ArrayDeque<String> answers = new ArrayDeque<>();
    static ArrayDeque<byte[]> packets = new ArrayDeque<>();
    static int x, y, floor, me, frames, held;
    static boolean inWorld;
    /** What a game has more of than others, by its seed. */
    static final int SOCIAL = 0, TROUBLE = 1, TROUBLE_TOO = 2, IDLE = 3, IDLE_TOO = 4, MAGIC = 5, MAGIC_TOO = 6, FIGHTS = 7;
    static int theme, fight;
    static int[] frame;

    static int r(int lo, int hi) { return lo + random.nextInt(hi - lo); }
    static boolean one(int in) { return random.nextInt(in) == 0; }

    static long hash(byte[] bytes, int off, int len) {
        long hash = 0xcbf29ce484222325L;
        for (int i = 0; i < len; i++) hash = (hash ^ (bytes[off + i] & 0xff)) * 0x100000001b3L;
        return hash;
    }

    static String hex(byte[] bytes, int off, int len) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < len; i++) s.append(String.format("%02x", bytes[off + i] & 0xff));
        return s.toString();
    }

    /** Splits what was sent back into packets. */
    static void sent(byte[] b, int off, int len) {
        for (int at = off; at < off + len; ) {
            int size = b[at] & 0xff;
            byte[] body;
            int op;
            if (size >= 160) {
                size = (size - 160) * 256 + (b[at + 1] & 0xff);
                op = b[at + 2] & 0xff;
                body = Arrays.copyOfRange(b, at + 3, at + 2 + size);
                at += 2 + size;
            } else if (size > 1) {
                op = b[at + 2] & 0xff;
                body = new byte[size - 1];
                body[size - 2] = b[at + 1];
                System.arraycopy(b, at + 3, body, 0, size - 2);
                at += 1 + size;
            } else {
                op = b[at + 1] & 0xff;
                body = new byte[0];
                at += 2;
            }
            // The original sends something left over from an older menu here.
            if (op == 247) body[6] = body[7] = 0;
            results.add("s " + op + " " + hex(body, 0, body.length));
        }
    }

    static ClientStream connect() throws IOException {
        String answer = answers.isEmpty() ? "0123456789abcdef 0" : answers.poll();
        out.println("L " + answer);
        if (answer.equals("-")) throw new IOException("refused");
        if (answer.endsWith(" 0") || answer.endsWith(" 25")) inWorld = false;
        ClientStream stream = new ClientStream();
        String[] parts = answer.split(" ");
        for (int i = 0; i < 16; i += 2) stream.in.add(Integer.parseInt(parts[0].substring(i, i + 2), 16));
        stream.in.add(Integer.parseInt(parts[1]));
        return stream;
    }

    protected void drawTextBox(String a, String b) {}

    // What the server might say

    static class Body {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        int bits, used;
        Body u8(int v) { bytes.write(v); return this; }
        Body u16(int v) { return u8(v >> 8).u8(v); }
        Body i32(int v) { return u16(v >> 16).u16(v); }
        Body i64(long v) { return i32((int) (v >> 32)).i32((int) v); }
        Body count(int v) { return v < 128 ? u8(v) : i32(v | 0x80000000); }
        Body text(String s) { for (char c : s.toCharArray()) u8(c); return this; }
        Body bit(int count, int v) {
            for (int i = count - 1; i >= 0; i--) {
                bits = bits << 1 | v >> i & 1;
                if (++used == 8) { u8(bits); bits = used = 0; }
            }
            return this;
        }
        Body end() { while (used != 0) bit(1, 0); return this; }
    }

    static Body body() { return new Body(); }

    static void send(String name, Body b) {
        int op = opcode.version.v204.server.get(Command.Server.valueOf("SV_" + name));
        byte[] bytes = b.bytes.toByteArray(), whole = new byte[bytes.length + 1];
        whole[0] = (byte) op;
        System.arraycopy(bytes, 0, whole, 1, bytes.length);
        packets.add(whole);
    }

    static void deliver() {
        while (!packets.isEmpty()) {
            byte[] p = packets.poll();
            out.println("p " + (p[0] & 0xff) + " " + hex(p, 1, p.length - 1));
            if (game.clientStream == null) continue;
            ArrayDeque<Integer> in = game.clientStream.in;
            if (p.length >= 160) {
                in.add(160 + p.length / 256);
                in.add(p.length & 255);
                for (byte b : p) in.add(b & 0xff);
            } else {
                in.add(p.length);
                in.add(p[p.length - 1] & 0xff);
                for (int i = 0; i < p.length - 1; i++) in.add(p[i] & 0xff);
            }
        }
    }

    static String words(int most) {
        StringBuilder s = new StringBuilder();
        for (int i = r(1, most + 1); i > 0; i--) s.append(WORDS[r(0, WORDS.length)]).append(i > 1 ? " " : "");
        return s.toString();
    }

    static Body chat(Body b, String s) {
        int len = ChatMessage.scramble(s);
        b.u8(len);
        for (int i = 0; i < len; i++) b.u8(ChatMessage.scrambledbytes[i]);
        return b;
    }

    static long name() {
        String[] names = {"zezima", "bob", "merlin 1", "andrew", "durial321", "lynx titan", "a", "abcdefghijkl", "q9", "gertrude"};
        return Utility.username2hash(names[r(0, names.length)]);
    }

    static int item() { return one(3) ? 10 : one(3) ? r(0, 200) : r(0, GameData.itemCount); }
    static int some() { return one(2) ? r(1, 10) : one(3) ? r(1, 30000) : r(1, 150000000); }

    static Body stacks(Body b, int most) {
        int count = r(0, most + 1);
        b.u8(count);
        for (int i = 0; i < count; i++) b.u16(item()).i32(some());
        return b;
    }

    static Body slot(Body b) {
        int id = item();
        b.u16(id | (GameData.itemWearable[id] != 0 && one(2) ? 0x8000 : 0));
        return GameData.itemStackable[id] == 0 ? b.count(some()) : b;
    }

    static void worldInfo() {
        send("WORLD_INFO", body().u16(me).u16(2304).u16(1776).u16(floor).u16(944));
    }

    static void moves(Body b, GameCharacter[] who, int from, int count) {
        b.bit(8, count - from);
        for (int i = from; i < count; i++) {
            int far = Math.max(Math.abs(who[i].currentX - game.localPlayer.currentX), Math.abs(who[i].currentY - game.localPlayer.currentY));
            if (far > 128 * 16 || one(40)) b.bit(4, 15);
            else if (one(3)) b.bit(2, 2).bit(3, r(0, 8));
            else if (one(10)) b.bit(2, 3).bit(4, r(0, 10));
            else b.bit(1, 0);
        }
    }

    static void players() {
        Body b = body().bit(11, x).bit(13, y).bit(4, fight > 0 ? r(8, 10) : r(0, 8));
        if (fight > 0) fight--;
        else if (theme == FIGHTS && one(80)) fight = r(3, 20);
        int known = game.playerCount;
        moves(b, game.players, Math.min(1, known), known);
        for (int i = known < 12 ? r(0, 3) : 0; i > 0; i--) {
            int index = r(1, 40);
            boolean here = index == me;
            for (int j = 0; j < known; j++) here |= game.players[j].serverIndex == index;
            if (!here) b.bit(11, index).bit(5, r(-9, 10)).bit(5, r(-9, 10)).bit(4, r(0, 10)).bit(1, r(0, 2));
        }
        send("REGION_PLAYERS", b.end());
    }

    static int npc() {
        while (true) {
            int kind = one(8) ? 43 : r(0, GameData.npcCount);
            boolean drawable = true;
            for (int i = 0; i < 12; i++) drawable &= drawable(GameData.npcSprite[kind][i]);
            if (drawable) return kind;
        }
    }

    static boolean drawable(int part) {
        return part < 0 || game.surface.spriteWidthFull[GameData.animationNumber[part]] > 0;
    }

    static void npcs() {
        Body b = body();
        int known = game.npcCount;
        moves(b, game.npcs, 0, known);
        for (int i = known < 15 ? r(0, 3) : 0; i > 0; i--) {
            int index = r(0, 60);
            boolean here = false;
            for (int j = 0; j < known; j++) here |= game.npcs[j].serverIndex == index;
            if (!here) b.bit(12, index).bit(5, r(-9, 10)).bit(5, r(-9, 10)).bit(4, r(0, 10)).bit(10, npc());
        }
        send("REGION_NPCS", b.end());
    }

    static void playerUpdates() {
        int count = Math.min(game.playerCount, r(1, 4));
        Body b = body().u16(count);
        for (int i = 0; i < count; i++) {
            GameCharacter who = game.players[r(0, game.playerCount)];
            b.u16(who.serverIndex);
            int kind = who.name.isEmpty() || one(3) ? 5 : r(0, 7);
            b.u8(kind);
            switch (kind) {
                case 0: b.u16(item()); break;
                case 1: case 6: chat(b, words(8)); break;
                case 2: b.u8(r(0, 12)).u8(r(0, 11)).u8(10); break;
                case 3: b.u16(r(0, GameData.projectileSprite)).u16(r(0, 60)); break;
                case 4: b.u16(r(0, GameData.projectileSprite)).u16(r(1, 40)); break;
                default:
                    b.u16(r(0, 1000)).i64(name());
                    int worn = one(6) ? r(0, 13) : 12;
                    b.u8(worn);
                    for (int j = 0; j < worn; j++) {
                        int part = one(3) ? 0 : 1 + r(0, GameData.animationCount);
                        b.u8(part < 256 && drawable(part - 1) ? part : 0);
                    }
                    b.u8(r(0, 10)).u8(r(0, 15)).u8(r(0, 15)).u8(r(0, 5)).u8(r(3, 124)).u8(one(4) ? 1 : 0);
            }
        }
        send("REGION_PLAYER_UPDATE", b);
    }

    static void npcUpdates() {
        int count = Math.min(game.npcCount, r(1, 4));
        Body b = body().u16(count);
        for (int i = 0; i < count; i++) {
            b.u16(game.npcs[r(0, game.npcCount)].serverIndex);
            if (one(2)) chat(b.u8(1).u16(one(2) ? me : r(1, 40)), words(12));
            else b.u8(2).u8(r(0, 12)).u8(r(0, 21)).u8(20);
        }
        send("REGION_NPC_UPDATE", b);
    }

    static Body near(Body b) {
        int far = (theme == MAGIC || theme == MAGIC_TOO) && !one(4) ? 3 : 14;
        return b.u8(r(-far, far + 1)).u8(r(-far, far + 1));
    }

    static void things(String name, int limit, int[] special, int gone, boolean wall) {
        Body b = body();
        for (int i = r(1, 9); i > 0; i--) {
            if (one(40)) { near(b.u8(255)); continue; }
            near(b.u16(one(6) ? gone : one(4) ? special[r(0, special.length)] : r(0, limit)));
            if (wall) b.u8(r(0, 4));
        }
        send(name, b);
    }

    static void groundItems() {
        Body b = body();
        for (int i = r(1, 9); i > 0; i--) {
            if (one(40)) near(b.u8(255));
            else if (game.groundItemCount > 0 && one(4)) {
                int j = r(0, game.groundItemCount);
                int dx = game.groundItemX[j] - game.localRegionX, dy = game.groundItemY[j] - game.localRegionY;
                if (Math.abs(dx) < 100 && Math.abs(dy) < 100) b.u16(game.groundItemId[j] | 0x8000).u8(dx).u8(dy);
            } else near(b.u16(item()));
        }
        send("REGION_GROUND_ITEMS", b);
    }

    static void sleepWord() {
        Body b = body();
        for (int left = 255; left > 0; ) {
            int run = Math.min(left, r(0, 60));
            b.u8(run);
            left -= run;
        }
        for (int row = 1; row < 40; row++)
            for (int left = 255; left > 0; ) {
                int run = Math.min(left, r(0, 120));
                b.u8(run);
                left -= run + 1;
            }
        send("SLEEP_OPEN", b);
    }

    static void bank() {
        int count = r(0, 80);
        Body b = body().u8(count).u8(one(4) ? 192 : r(48, 193));
        for (int i = 0; i < count; i++) b.u16(r(0, GameData.itemCount)).count(some());
        send("BANK_OPEN", b);
    }

    static void inventory() {
        int[] runes = {31, 32, 33, 34, 35, 36, 38, 40, 41, 42, 46, 619, 825};
        int first = theme == MAGIC || theme == MAGIC_TOO ? runes.length : 0, count = r(first, 31);
        Body b = body().u8(count);
        for (int i = 0; i < first; i++) b.u16(runes[i]).count(one(6) ? 1 : r(100, 40000));
        for (int i = first; i < count; i++) slot(b);
        send("INVENTORY_ITEMS", b);
    }

    static void stats() {
        Body b = body();
        for (int i = 0; i < 36; i++) b.u8(one(2) ? r(1, 100) : 99);
        for (int i = 0; i < 18; i++) b.i32(r(0, 50000000));
        send("PLAYER_STAT_LIST", b.u8(r(0, 113)));
    }

    static void flags(String name, int count) {
        Body b = body();
        for (int i = 0; i < count; i++) b.u8(r(0, 2));
        send(name, b);
    }

    static void friends() {
        int count = r(0, 12);
        Body b = body().u8(count);
        for (int i = 0; i < count; i++) b.i64(one(3) ? name() : r(1, 1 << 30)).u8(one(2) ? 0 : one(2) ? 255 : r(1, 240));
        send("FRIEND_LIST", b);
        count = r(0, 9);
        b = body().u8(count);
        for (int i = 0; i < count; i++) b.i64(one(3) ? name() : r(1, 1 << 30));
        send("IGNORE_LIST", b);
    }

    static void arrive() {
        int[] place = PLACES[r(0, PLACES.length)];
        x = place[0] + r(-20, 21);
        y = place[1] + r(-20, 21);
        floor = place[2];
        worldInfo();
        players();
    }

    /** Everything a server sends to someone who has just logged in. */
    static void enter() {
        me = r(1, 40);
        arrive();
        stats();
        inventory();
        friends();
        flags("PLAYER_QUEST_LIST", 50);
        flags("PRIVACY_SETTINGS", 4);
        if (one(2)) flags("GAME_SETTINGS", 3);
        if (one(2)) send("WELCOME", body().i32(r(0, 1 << 30)).u16(r(0, 3)).u8(one(2) ? r(200, 202) : r(0, 30)).u16(r(0, 4)));
        inWorld = true;
    }

    static void serverSays() {
        if (one(3)) {
            if (one(3)) { x += r(-1, 2); y += r(-1, 2); }
            players();
            npcs();
            return;
        }
        switch (r(0, 64)) {
            case 0: case 1: case 2: case 3: case 4: case 5: playerUpdates(); break;
            case 6: case 7: case 8: npcUpdates(); break;
            case 9: case 10: case 11: case 12:
                things("REGION_OBJECTS", GameData.objectCount, new int[] {97, 274, 1031, 1036, 1147, 74, 1142, 1, 2, 60, 64}, 60000, false);
                break;
            case 13: case 14: things("REGION_WALL_OBJECTS", GameData.wallObjectCount, new int[] {1, 2, 8, 20}, 1, true); break;
            case 15: case 16: case 17: groundItems(); break;
            case 18: case 19: case 20:
                String[] kinds = {"", "", "@bor@", "@que@", "@pri@", "@gre@"};
                send("MESSAGE", body().text(kinds[r(0, 6)] + words(20)));
                break;
            case 21: inventory(); break;
            case 22: case 23: send("INVENTORY_ITEM_UPDATE", slot(body().u8(r(0, Math.min(30, game.inventoryItemsCount + 1))))); break;
            case 24: if (game.inventoryItemsCount > 0) send("INVENTORY_ITEM_REMOVE", body().u8(r(0, game.inventoryItemsCount))); break;
            case 25: stats(); break;
            case 26: send("PLAYER_STAT_UPDATE", body().u8(r(0, 18)).u8(r(0, 100)).u8(r(1, 100)).i32(r(0, 9999999))); break;
            case 27: send("PLAYER_STAT_EXPERIENCE_UPDATE", body().u8(r(0, 18)).i32(r(0, 9999999))); break;
            case 28: send("PLAYER_STAT_EQUIPMENT_BONUS", body().u8(r(0, 90)).u8(r(0, 90)).u8(r(0, 90)).u8(r(0, 90)).u8(r(0, 90))); break;
            case 29: send("PLAYER_STAT_FATIGUE", body().u16(r(0, 751))); break;
            case 30: flags("PRAYER_STATUS", GameData.prayerCount); break;
            case 31: flags("GAME_SETTINGS", 3); break;
            case 32: if (one(4)) send("PLAYER_DIED", body()); break;
            case 33: if (one(4)) send("APPEARANCE", body()); break;
            case 34:
                String[] sounds = {"advance", "anvil", "click", "coins", "death", "eat", "nothing", "retreat"};
                send("SOUND", body().text(sounds[r(0, sounds.length)]));
                break;
            case 35: send("TELEPORT_BUBBLE", near(body().u8(r(0, 2)))); break;
            case 36: if (one(4)) send("SYSTEM_UPDATE", body().u16(r(0, 100))); break;
            case 37: case 38: send(one(2) ? "SERVER_MESSAGE" : "SERVER_MESSAGE_ONTOP", body().text(words(60).replace("wait...", "%"))); break;
            case 39: case 40:
                int count = r(1, 6);
                Body b = body().u8(count);
                for (int i = 0; i < count; i++) { String s = words(6); b.u8(s.length()).text(s); }
                send("OPTION_LIST", b);
                break;
            case 41: send("OPTION_LIST_CLOSE", body()); break;
            case 42: if (one(3)) sleepWord(); break;
            case 43: case 44: case 45:
                count = r(0, 41);
                b = body().u8(count).u8(r(0, 2)).u8(r(50, 200)).u8(r(20, 100));
                for (int i = 0; i < count; i++) b.u16(item()).u16(one(4) ? 0 : r(0, 50)).u8(r(-100, 128));
                send("SHOP_OPEN", b);
                break;
            case 46: case 47: case 48: bank(); break;
            case 49: send("BANK_UPDATE", game.showDialogBank && game.newBankItemCount > 1 && one(2)
                ? body().u8(r(0, game.newBankItemCount)).u16(0).count(0)
                : body().u8(r(0, Math.min(190, game.newBankItemCount + 1))).u16(item()).count(some())); break;
            case 50: case 51: case 52: send("TRADE_OPEN", body().u16(who())); break;
            case 53: case 54: case 55: send("DUEL_OPEN", body().u16(who())); break;
            case 56: send("TRADE_CONFIRM_OPEN", stacks(stacks(body().i64(name()), 12), 12)); break;
            case 57:
                b = stacks(stacks(body().i64(name()), 8), 8);
                for (int i = 0; i < 4; i++) b.u8(r(0, 2));
                send("DUEL_CONFIRM_OPEN", b);
                break;
            case 58: friends(); break;
            case 59: send("FRIEND_STATUS_CHANGE", body().i64(name()).u8(one(2) ? 0 : 255)); break;
            case 60:
                String s = words(8);
                int len = ChatMessage.scramble(s);
                b = body().i64(name()).i32(r(0, 500));
                for (int i = 0; i < len; i++) b.u8(ChatMessage.scrambledbytes[i]);
                send("FRIEND_MESSAGE", b);
                break;
            case 61: if (one(3)) arrive(); break;
            case 62: send("REGION_ENTITY_UPDATE", body().u16(r(-40, 41)).u16(r(-40, 41)).u16(r(-40, 41)).u16(r(-40, 41))); break;
            default: if (one(8)) send("CLOSE_CONNECTION", body()); else send("LOGOUT_DENY", body());
        }
    }

    static int who() { return game.playerCount == 0 || one(6) ? r(1, 40) : game.players[r(0, game.playerCount)].serverIndex; }

    static void dialogPackets() {
        if (game.isSleeping && one(60)) send("SLEEP_CLOSE", body());
        if (game.isSleeping && one(40)) send("PLAYER_STAT_FATIGUE_ASLEEP", body().u16(r(0, 751)));
        if (game.isSleeping && one(60)) send("SLEEP_INCORRECT", body());
        if (game.showDialogTrade) {
            if (one(40)) send("TRADE_ITEMS", stacks(body(), 12));
            if (one(30)) flags("TRADE_STATUS", 1);
            if (one(30)) flags("TRADE_RECIPIENT_STATUS", 1);
        }
        if (game.showDialogDuel) {
            if (one(40)) send("DUEL_UPDATE", stacks(body(), 8));
            if (one(40)) flags("DUEL_SETTINGS", 4);
            if (one(30)) flags("DUEL_ACCEPTED", 1);
            if (one(30)) flags("DUEL_OPPONENT_ACCEPTED", 1);
        }
        if ((game.showDialogTrade || game.showDialogTradeConfirm) && one(150)) send("TRADE_CLOSE", body());
        if ((game.showDialogDuel || game.showDialogDuelConfirm) && one(150)) send("DUEL_CLOSE", body());
        if (game.showDialogShop && one(150)) send("SHOP_CLOSE", body());
        if (game.showDialogBank && one(150)) send("BANK_CLOSE", body());
    }

    // What the player might do

    static java.awt.event.MouseEvent mouse(int x, int y, int button) {
        int mods = button == 2 ? java.awt.event.InputEvent.META_MASK : 0;
        return new java.awt.event.MouseEvent(game, 0, 0, mods, x, y, 1, false);
    }

    static void moveTo(int x, int y) {
        out.println((held == 0 ? "m " : "g ") + x + " " + y);
        if (held == 0) game.mouseMoved(mouse(x, y, 0)); else game.mouseDragged(mouse(x, y, held));
    }

    static void press(int button) {
        held = button;
        out.println("d " + game.mouseX + " " + game.mouseY + " " + button);
        game.mousePressed(mouse(game.mouseX, game.mouseY, button));
    }

    static void release() {
        if (held == 0) return;
        held = 0;
        out.println("u " + game.mouseX + " " + game.mouseY);
        game.mouseReleased(mouse(game.mouseX, game.mouseY, 0));
    }

    static void click(int x, int y, int button) {
        release();
        moveTo(x, y);
        if (one(2)) tick();
        press(button);
        if (one(2)) tick();
        release();
    }

    static java.awt.event.KeyEvent key(int code, int c) {
        return new java.awt.event.KeyEvent(game, 0, 0, 0, code, (char) c);
    }

    static void type(int code, int c) {
        out.println("k " + code + " " + c);
        game.keyPressed(key(code, c));
        if (one(2)) tick();
        out.println("K " + code);
        game.keyReleased(key(code, c));
    }

    static void write(String s, boolean enter) {
        for (char c : s.toCharArray()) type(0, c);
        if (one(6)) type(8, 8);
        if (enter) type(10, 10);
    }

    /** Breaks the connection, or sends nothing for so long that it counts as broken. */
    static void trouble() {
        answers.clear();
        for (int i = one(4) ? r(9, 12) : one(2) ? 0 : r(0, 4); i > 0; i--) answers.add("-");
        int[] codes = {0, 25, 1, 1, 1, 3, 4, 14};
        answers.add(String.format("%016x %d", random.nextLong() | 1, codes[r(0, codes.length)]));
        if (one(4)) {
            while (!packets.isEmpty() || !game.clientStream.in.isEmpty()) tick();
            for (int i = 0; i < 1010; i++) if (game.loggedIn != 0) tick();
        } else {
            if (one(2) && packets.isEmpty() && game.clientStream.in.isEmpty()) { serverSays(); deliver(); }
            out.println("x");
            game.clientStream.broken = true;
            for (int i = 0; i < 40 && game.clientStream.broken && game.loggedIn != 0; i++) step();
        }
        answers.clear();
        step();
    }

    /** Packets that make no sense. The client leaves. */
    static void nonsense() {
        if (one(2)) send("PLAYER_STAT_UPDATE", body().u8(r(18, 200)).u8(1).u8(1).i32(1));
        else send("INVENTORY_ITEM_UPDATE", body().u8(r(40, 200)).u16(10).u8(1));
        while (!packets.isEmpty() || !game.clientStream.in.isEmpty()) tick();
        step();
    }

    /** Does nothing until the client leaves by itself. */
    static void idle() {
        release();
        for (int i = 0; i < 4700 && game.loggedIn != 0 && game.logoutTimeout == 0; i++) {
            if (i % 200 == 0 && packets.isEmpty() && game.clientStream.in.isEmpty()) players();
            tick();
        }
        step();
        if (one(3)) send("LOGOUT_DENY", body());
        else if (one(2)) send("CLOSE_CONNECTION", body());
        else { out.println("x"); game.clientStream.broken = true; }
        for (int i = 0; i < 5; i++) step();
    }

    /** Clicks on spells and prayers, and uses the chosen spell or item on things. */
    static boolean cast() {
        boolean chosen = game.selectedSpell >= 0 || game.selectedItemInventoryIndex >= 0;
        if (!chosen && one(12)) {
            int spell = one(2) ? r(0, GameData.spellCount) : -1, item = -1;
            if (spell < 0 && game.inventoryItemsCount > 0) {
                item = r(0, game.inventoryItemsCount);
                game.selectedItemName = GameData.itemName[game.inventoryItemId[item]];
            }
            game.selectedSpell = spell;
            game.selectedItemInventoryIndex = item;
            out.println("z " + spell + " " + item);
        }
        if (chosen && one(3)) {
            if (one(3)) { release(); moveTo(512 - 33 + r(4, 30), r(3, 36)); step(); click(r(300, 505), r(40, 240), 1); }
            else {
                click(256 + r(-120, 120), 180 + r(-80, 80), one(3) ? 1 : 2);
                step();
                if (game.showRightClickMenu) click(game.menuX + r(5, game.menuWidth), game.menuY + r(16, game.menuHeight), 1);
            }
            return true;
        }
        if (game.showUiTab == 4 && one(2)) {
            if (one(8)) click(r(314, 509), r(37, 60), 1);
            else if (one(5)) click(r(497, 510), r(60, 150), 1);
            else if (one(2)) click(r(320, 495), r(62, 148), 1);
            else moveTo(r(320, 495), r(62, 148));
            if (one(12)) stats();
            return true;
        }
        if (one(20)) {
            // Often straight to an item, to use it.
            boolean items = one(3);
            release();
            moveTo(512 - 33 * (items ? 1 : 4) + r(4, 30), r(3, 36));
            if (!items) return true;
            step();
            click(r(270, 505), r(40, 240), 2);
            step();
            if (game.showRightClickMenu) click(game.menuX + r(5, game.menuWidth), game.menuY + r(16, game.menuHeight), 1);
            return true;
        }
        return false;
    }

    static boolean chatUp() {
        if (game.showUiTab == 5 && one(3)) {
            if (one(4)) click(r(314, 509), r(37, 60), 1);
            else if (one(3)) click(r(320, 500), r(200, 220), 1);
            else click(r(320, 505), r(62, 200), 1);
            return true;
        }
        if (one(30)) { release(); moveTo(512 - 33 * 5 + r(4, 30), r(3, 36)); return true; }
        return false;
    }

    static void playerDoes() {
        if ((theme == MAGIC || theme == MAGIC_TOO) && cast()) return;
        if (theme == SOCIAL && chatUp()) return;
        if (theme == FIGHTS && fight > 0 && one(8)) { click(r(1, 190), r(12, 120), 1); return; }
        boolean away = game.isSleeping || game.showAppearanceChange;
        if (game.showAppearanceChange && one(30)) { click(256 + r(-20, 20), 316 + r(-8, 8), 1); return; }
        if (game.showDialogWelcome || game.showDialogServermessage) if (one(20)) { click(256, r(100, 330), 1); return; }
        if (game.showDialogSocialInput != 0 || game.showDialogReportAbuseStep == 2 || game.isSleeping)
            if (one(10)) { write(one(3) ? words(5) : Utility.hash2username(name()), true); return; }
        if (game.showRightClickMenu && one(2)) {
            click(game.menuX + r(-3, game.menuWidth + 3), game.menuY + r(-3, game.menuHeight + 3), 1);
            return;
        }
        if ((game.showDialogTrade || game.showDialogDuel) && one(3)) {
            // The player's own items.
            for (int i = r(1, 12); i > 0; i--) click(22 + r(217, 462), 36 + r(31, 235), 1);
            return;
        }
        int tab = game.showUiTab;
        switch (r(0, 40)) {
            case 0: case 1: case 2: case 3: release(); moveTo(512 - 33 * r(1, 7) + r(4, 30), r(3, 36)); break;
            case 4: if (!away) write(one(6) ? "::" + words(2) : words(6), true); break;
            case 5: type(one(2) ? 37 : 39, 0xffff); break;
            case 6:
                int code = one(2) ? 37 : 39;
                out.println("k " + code + " 65535");
                game.keyPressed(key(code, 0xffff));
                for (int i = r(1, 20); i > 0; i--) step();
                out.println("K " + code);
                game.keyReleased(key(code, 0xffff));
                break;
            case 7: click(r(0, 512), r(330, 346), 1); break;
            case 8: if (one(10)) type(112, 0xffff); break;
            case 9:
                if (!game.showDialogTrade && !game.showDialogDuel) break;
                press(one(2) ? 1 : 2);
                for (int i = r(20, one(4) ? 500 : 80); i > 0; i--) tick();
                step();
                release();
                break;
            case 10: click(r(490, 512), r(260, 330), 1); break;
            case 11: case 12: case 13: case 14: case 15: case 16:
                if (tab != 0) { click(r(300, 512), r(36, tab == 6 ? 300 : 260), one(5) ? 2 : 1); break; }
            case 17: case 18: case 19: case 20: case 21: case 22: click(r(0, 512), r(0, 334), one(4) ? 2 : 1); break;
            case 23: case 24: case 25: click(r(60, 460), r(30, 300), 1); break;
            case 26: case 27: case 28: click(256 + r(-60, 60), 150 + r(-60, 60), 1); break;
            default: moveTo(Math.max(0, Math.min(511, game.mouseX + r(-25, 26))), Math.max(0, Math.min(345, game.mouseY + r(-25, 26))));
        }
    }

    static void logIn() {
        inWorld = false;
        release();
        if (game.loginScreen == 0) {
            if (one(4)) click(r(0, 512), r(200, 346), 1);
            else if (game.members) click(256, 290, 1);
            else click(one(5) ? 156 : 356, 280, 1);
        } else if (game.loginScreen == 1) click(256, 297, 1);
        else if (one(6)) click(r(140, 512), r(230, 330), 1);
        else {
            click(140 + r(-60, 60), 268, 1);
            for (int i = 0; i < 14; i++) type(8, 8);
            write(one(8) ? "" : Utility.hash2username(name()), true);
            for (int i = 0; i < 20; i++) type(8, 8);
            write("password" + r(0, 999), false);
            answers.clear();
            if (one(2)) answers.add(one(4) ? "-" : one(4) ? "0000000000000000 0"
                : String.format("%016x %d", random.nextLong() | 1, r(2, 24)));
            else answers.add(String.format("%016x %d", random.nextLong() | 1, one(3) ? 25 : 0));
            if (one(2)) type(10, 10); else click(410, 250, 1);
            step();
            answers.clear();
        }
        step();
    }

    static void tick() {
        deliver();
        clock += 20;
        game.handleInputs();
        out.println("t");
        for (String result : results) out.println(result);
        results.clear();
    }

    static void paintFrame() {
        game.draw();
        frames++;
        out.println("f " + Long.toHexString(RenderHash.of(game.surface.pixels)));
        if (frame != null) for (int f : frame) if (f == frames) try (OutputStream o = new FileOutputStream("java-" + seed + "-" + f + ".ppm")) {
            o.write("P6 512 346 255\n".getBytes());
            byte[] b = new byte[512 * 346 * 3];
            for (int i = 0; i < 512 * 346; i++) for (int c = 0; c < 3; c++) b[i * 3 + c] = (byte) (game.surface.pixels[i] >> 16 - 8 * c);
            o.write(b);
            PrintWriter w = new PrintWriter("java-" + seed + "-" + f + ".scene");
            w.println("player " + game.localPlayer.currentX + " " + game.localPlayer.currentY + " floor " + game.lastHeightOffset + " " + game.fogOfWar);
            for (int y = 0; y < 96; y++) {
                w.print("flags " + y);
                for (int x = 0; x < 96; x++) w.print(" " + game.world.objectAdjacency[x][y]);
                w.println();
            }
            Scene s = game.scene;
            w.println("camera " + game.cameraAutoRotatePlayerX + " " + game.cameraAutoRotatePlayerY + " sway " + game.cameraRotationX + " " + game.cameraRotationY
                + " turn " + game.cameraRotation + " " + game.cameraAngle + " " + game.anInt707 + " zoom " + game.cameraZoom);
            for (int i = 0; i <= s.modelCount; i++) {
                GameModel m = s.models[i];
                long shape = 0;
                for (int v = 0; v < m.numVertices; v++) shape = shape * 31 + m.vertexTransformedX[v] * 7 + m.vertexTransformedY[v] * 3 + m.vertexTransformedZ[v];
                w.println(i + " key " + (i == s.modelCount ? 0 : m.key) + " size " + m.numVertices + " " + m.numFaces + " depth " + m.depth + " " + m.visible + " shape " + shape);
            }
            w.close();
        } catch (IOException e) { throw new RuntimeException(e); }
    }

    static void step() {
        for (int i = r(1, 4); i > 0; i--) tick();
        paintFrame();
    }

    static class RenderHash {
        static long of(int[] values) {
            long hash = 0xcbf29ce484222325L;
            for (int value : values) hash = (hash ^ (value & 0xffffffffL)) * 0x100000001b3L;
            return hash;
        }
    }

    /** Arguments: folder, seed, frames, then frames to keep as pictures. */
    public static void main(String[] args) {
        PrintStream console = System.out;
        try {
            run(args, console);
        } catch (Throwable error) {
            if (out != null) out.close();
            error.printStackTrace(console);
            System.exit(1);
        }
        System.exit(0);
    }

    static void run(String[] args, PrintStream console) throws Exception {
        seed = Long.parseLong(args[1]);
        int limit = Integer.parseInt(args[2]);
        frame = Arrays.stream(args).skip(3).mapToInt(Integer::parseInt).toArray();
        random = new Random(seed * 7919);
        theme = (int) (seed % 8);
        int idleAt = theme == IDLE || theme == IDLE_TOO ? r(60, limit / 2) : limit;
        System.setOut(new PrintStream(OutputStream.nullOutputStream()));
        ByteArrayOutputStream errors = new ByteArrayOutputStream();
        System.setErr(new PrintStream(errors, true));
        Math.random();
        Field field = Class.forName("java.lang.Math$RandomNumberGeneratorHolder").getDeclaredField("randomNumberGenerator");
        field.setAccessible(true);
        ((Random) field.get(null)).setSeed(seed);
        out = new PrintWriter(new BufferedWriter(new FileWriter(args[0] + "/game" + seed + ".txt")));
        game = new GameOracle();
        game.appletMode = false;
        game.members = seed % 2 == 0;
        game.loadJagexFonts();
        game.startGame();
        game.appletMode = true;
        out.println(game.members ? "members" : "free");
        for (int i = 0; i < 40; i++) step();
        while (frames < limit) {
            if (game.loggedIn == 0) { logIn(); continue; }
            if (!inWorld) { step(); enter(); }
            // Packets about people depend on who is there, so the ones before have to be read first.
            if (one(3) && packets.isEmpty() && game.clientStream.in.isEmpty()) serverSays();
            dialogPackets();
            if (theme == TROUBLE || theme == TROUBLE_TOO) {
                if (one(120)) { trouble(); continue; }
                if (one(400)) { nonsense(); continue; }
            }
            if (frames >= idleAt && game.loggedIn != 0) { idle(); idleAt = limit; continue; }
            playerDoes();
            step();
        }
        out.close();
        if (errors.size() > 0) {
            console.println("seed " + seed + ": the original reported errors\n" + errors.toString().lines().limit(12).reduce("", (a, b) -> a + b + "\n"));
        }
    }
}
