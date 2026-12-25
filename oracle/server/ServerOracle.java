package com.openrsc.server;

import com.openrsc.server.constants.*;
import com.openrsc.server.login.*;
import com.openrsc.server.model.*;
import com.openrsc.server.model.container.Item;
import com.openrsc.server.model.entity.GameObject;
import com.openrsc.server.model.entity.npc.Npc;
import com.openrsc.server.model.entity.player.Player;
import com.openrsc.server.net.*;
import com.openrsc.server.net.rsc.*;
import com.openrsc.server.plugins.Functions;
import com.openrsc.server.plugins.triggers.PlayerLoginTrigger;
import com.openrsc.server.util.Clock;
import com.openrsc.server.util.rsc.*;
import io.netty.buffer.Unpooled;
import io.netty.channel.embedded.EmbeddedChannel;
import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.util.*;

/**
 * Plays scripts on the original server, one tick at a time, and writes down everything it sends.
 *
 * ServerOracle <settings> <output folder> <script>...
 */
public class ServerOracle {
    static Server server;
    static PrintWriter out;
    static final Link[] links = new Link[16];
    /** Slots that answer menus and use shops and banks by themselves, one packet a tick: what the next choice comes from. */
    static final int[] auto = new int[16];
    static final List<Deque<int[]>> later = new ArrayList<>();
    /** What to answer in the next menus, before anything is left to chance. */
    static final List<Deque<Integer>> picks = new ArrayList<>();
    static { for (int i = 0; i < 16; i++) { later.add(new ArrayDeque<>()); picks.add(new ArrayDeque<>()); } }

    static class Link extends EmbeddedChannel {
        Link(io.netty.channel.ChannelHandler handler) { super(handler); }
        @Override protected SocketAddress remoteAddress0() { return new InetSocketAddress("127.0.0.1", 5000); }
        /** Nobody before they are in the game and after they have left. */
        Player player() {
            ConnectionAttachment attached = attr(RSCConnectionHandler.attachment).get();
            return attached == null ? null : attached.player.get();
        }
    }

    public static void main(String[] args) {
        try {
            play(args);
            System.exit(0);
        } catch (Throwable e) {
            e.printStackTrace();
            System.exit(1);
        }
    }

    static void play(String[] args) throws Exception {
        for (int i = 2; i < args.length; i++) {
            Clock.DICE.setSeed(1);
            server = new Server(args[0]);
            server.start();
            String name = Paths.get(args[i]).getFileName().toString().replaceAll("\\..*", "");
            out = new PrintWriter(new BufferedWriter(new FileWriter(args[1] + "/" + name + ".java.txt")));
            Clock.DICE.setSeed(name.hashCode());
            for (String line : Files.readAllLines(Paths.get(args[i]))) if (!line.isBlank() && !line.startsWith("#")) step(line.split(" "));
            out.close();
        }
    }

    static void step(String[] words) throws Exception {
        if (words[0].equals("tick")) {
            for (int n = words.length > 1 ? Integer.parseInt(words[1]) : 1; n > 0; n--) tick();
            return;
        }
        int slot = Integer.parseInt(words[1]);
        if (words[0].equals("join")) {
            join(slot, words[2]);
            return;
        }
        Link link = links[slot];
        if (words[0].equals("back")) {
            // Only if they have left.
            if (link == null || link.player() == null) join(slot, words[2]);
            return;
        }
        if (words[0].equals("send")) {
            byte[] body = new byte[words.length > 3 ? words[3].length() / 2 : 0];
            for (int i = 0; i < body.length; i++) body[i] = (byte) Integer.parseInt(words[3].substring(i * 2, i * 2 + 2), 16);
            send(slot, Integer.parseInt(words[2]), body);
            return;
        }
        if (words[0].equals("auto")) {
            auto[slot] = Integer.parseInt(words[2]);
            picks.get(slot).clear();
            return;
        }
        if (words[0].equals("pick")) {
            for (int i = 2; i < words.length; i++) picks.get(slot).add(Integer.parseInt(words[i]));
            return;
        }
        if (words[0].equals("drop")) {
            link.close();
            return;
        }
        Player player = link.player();
        if (player == null) return;
        int[] n = Arrays.stream(words).skip(2).filter(w -> w.matches("-?\\d+")).mapToInt(Integer::parseInt).toArray();
        switch (words[0]) {
            case "visit": {
                List<Npc> all = new ArrayList<>();
                for (Npc npc : server.getWorld().getNpcs()) if (npc.getID() == n[0]) all.add(npc);
                if (!all.isEmpty()) player.teleport(all.get(n[1] % all.size()).getX(), all.get(n[1] % all.size()).getY());
                break;
            }
            case "npc": {
                Npc best = nearest(n[1], player);
                if (best != null) at(slot, n[0], best.getIndex(), words.length > 4 ? words[4] : "");
                break;
            }
            case "other": if (links[n[1]].player() != null) at(slot, n[0], links[n[1]].player().getIndex(), words.length > 4 ? words[4] : ""); break;
            case "stand": stand(player, n[0], n[1]); break;
            case "clear": for (Item item : new ArrayList<>(player.getCarriedItems().getInventory().getItems())) player.getCarriedItems().getInventory().remove(item, true); break;
            case "note": {
                String key = words[2], what = words[3];
                if (what.equals("-")) player.getCache().remove(key);
                else if (what.matches("true|false")) player.getCache().store(key, (Boolean) what.equals("true"));
                else if (what.matches("-?\\d+L")) player.getCache().store(key, Long.parseLong(what.replace("L", "")));
                else if (what.matches("-?\\d+")) player.getCache().set(key, Integer.parseInt(what));
                else player.getCache().store(key, what);
                break;
            }
            case "weak": {
                // One hit from death.
                Npc npc = nearest(n[0], player);
                if (npc != null) npc.getSkills().setLevel(3, 1);
                break;
            }
            case "meet": {
                // Somebody whom only a script brings, unless they are here.
                Npc npc = nearest(n[0], player);
                if (npc == null || far(npc, player) > 8) Functions.addnpc(n[0], player.getX(), player.getY(), 300000, player);
                break;
            }
            case "tired": player.setFatigue(n[0]); break;
            case "points": player.setQuestPoints(n[0]); break;
            case "thing": server.getWorld().registerGameObject(new GameObject(server.getWorld(), Point.location(n[1], n[2]), n[0], n[3], n[4])); break;
            case "tele": player.teleport(n[0], n[1]); break;
            case "give": player.getCarriedItems().getInventory().add(new Item(n[0], n[1])); break;
            case "bank": player.getBank().add(new Item(n[0], n[1]), false); break;
            case "level": player.getSkills().setLevelTo(n[0], n[1]); break;
            case "current": player.getSkills().setLevel(n[0], n[1]); break;
            case "quest": player.updateQuestStage(n[0], n[1]); break;
            default: throw new IllegalArgumentException(String.join(" ", words));
        }
    }

    static int choose(int slot, int of) {
        auto[slot] = auto[slot] * 1103515245 + 12345;
        return (auto[slot] >>> 16) % of;
    }

    static void react(int slot, int opcode, byte[] body) {
        Deque<int[]> then = later.get(slot);
        if (opcode == 245) {
            Integer pick = picks.get(slot).poll();
            then.add(new int[] {116, pick == null ? choose(slot, body[0]) : pick % body[0]});
        } else if (opcode == 101 && body[0] > 0) {
            // Two of something and one of it back, then something else.
            int a = 4 + 5 * choose(slot, body[0]), b = 4 + 5 * choose(slot, body[0]);
            for (int[] deal : new int[][] {{236, a}, {236, a}, {221, a}, {236, b}, {221, b}}) {
                int at = deal[1];
                then.add(new int[] {deal[0], body[at], body[at + 1], 0, 0, body[at + 2], body[at + 3]});
            }
            then.add(new int[] {166});
        } else if (opcode == 42) {
            then.add(new int[] {23, 0, 10, 0, 7, 0, 0, 0, 0});
            if (body[0] != 0) then.add(new int[] {22, body[2], body[3], 0, 2, 0, 0, 0, 0});
            then.add(new int[] {22, 0, 10, 0, 3, 0, 0, 0, 0});
            then.add(new int[] {212});
        }
    }

    /** The first of the nearest. */
    static Npc nearest(int id, Player player) {
        Npc best = null;
        for (Npc npc : server.getWorld().getNpcs()) if (npc.getID() == id && (best == null || far(npc, player) < far(best, player))) best = npc;
        return best;
    }

    static int far(Npc npc, Player player) {
        return Math.max(Math.abs(npc.getX() - player.getX()), Math.abs(npc.getY() - player.getY()));
    }

    static void send(int slot, int opcode, byte[] body) {
        // Nobody before they are in the game, or after they have been sent away.
        if (!links[slot].isOpen() || links[slot].player() == null) return;
        links[slot].writeInbound(new Packet(opcode, Unpooled.wrappedBuffer(body)));
    }

    /** A packet about somebody, with more after their number. */
    static void at(int slot, int opcode, int index, String more) {
        byte[] body = new byte[2 + more.length() / 2];
        body[0] = (byte) (index >> 8);
        body[1] = (byte) index;
        for (int i = 2; i < body.length; i++) body[i] = (byte) Integer.parseInt(more.substring(i * 2 - 4, i * 2 - 2), 16);
        send(slot, opcode, body);
    }

    /** Puts a player next to the scenery at a place: on the nearest free tile from where it can be used. */
    static void stand(Player player, int x, int y) {
        for (int ring = 1; ring <= 3; ring++) {
            for (int dy = -1; dy <= ring; dy++) for (int dx = -1; dx <= ring; dx++) {
                if (Math.max(dx, dy) != ring && dx != -1 && dy != -1 || !server.getWorld().withinWorld(x + dx, y + dy)) continue;
                if ((server.getWorld().getTile(x + dx, y + dy).traversalMask & 64) != 0) continue;
                player.teleport(x + dx, y + dy);
                GameObject object = player.getViewArea().getGameObject(new Point(x, y));
                if (object == null || player.atObject(object)) return;
            }
        }
        player.teleport(x, y);
    }

    static void tick() {
        // Clients say that they are still there every five seconds or so.
        if (server.getCurrentTick() % 8 == 0) for (int slot = 0; slot < links.length; slot++) {
            if (links[slot] != null && links[slot].player() != null) send(slot, 67, new byte[0]);
        }
        for (int slot = 0; slot < links.length; slot++) {
            int[] next = later.get(slot).poll();
            if (next == null) continue;
            byte[] body = new byte[next.length - 1];
            for (int i = 0; i < body.length; i++) body[i] = (byte) next[i + 1];
            send(slot, next[0], body);
        }
        server.getLoginExecutor().run();
        Clock.now += 640;
        server.run();
        out.println("tick " + server.getCurrentTick());
        for (int slot = 0; slot < links.length; slot++) {
            if (links[slot] == null) continue;
            for (Object message; (message = links[slot].readOutbound()) != null; ) {
                Packet packet = (Packet) message;
                byte[] body = new byte[packet.getBuffer().readableBytes()];
                packet.getBuffer().readBytes(body);
                StringBuilder hex = new StringBuilder();
                for (byte b : body) hex.append(String.format("%02x", b));
                out.println(slot + " " + packet.getID() + " " + hex);
                if (auto[slot] != 0) react(slot, packet.getID(), body);
            }
        }
    }

    static void join(int slot, String name) throws Exception {
        if (!server.getDatabase().playerExists(name)) {
            server.getDatabase().createPlayer(name, "", DataConversions.hashPassword("x", null), Clock.now / 1000, "127.0.0.1");
        }
        Link link = links[slot] = new Link(new RSCConnectionHandler(server));
        ConnectionAttachment attachment = link.attr(RSCConnectionHandler.attachment).get();
        ClientLimitations limits = new ClientLimitations(203);
        // The same as LoginPacketHandler does once it has read the packet, without the ciphers.
        server.getLoginExecutor().add(new LoginRequest(server, link, name, "x", true, 203, false, null) {
            @Override public void loginValidated(int response) {
                getChannel().writeAndFlush(new PacketBuilder().writeByte((byte) response).toPacket());
                if (response > 1 && response != 25) getChannel().close();
            }
            @Override public void loadingComplete(Player player) {
                attachment.player.set(player);
                attachment.authenticClient.set((short) 203);
                if (player.getLastLogin() == 0L) {
                    player.setInitialLocation(FIRST);
                    player.setChangingAppearance(true);
                }
                player.setClientVersion(203);
                player.setClientLimitations(limits);
                server.getPluginHandler().handlePlugin(PlayerLoginTrigger.class, player, new Object[] {player});
                ActionSender.sendLogin(player);
            }
        });
    }

    static final Point FIRST = Point.location(216, 744);
}
