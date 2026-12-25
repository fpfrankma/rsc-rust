"""Copies the original server to the folder given, with its clock, dice and hash orders pinned, no network and no timers.

patch.py <original server folder> <to>
"""
import pathlib, re, shutil, sys

server, to = map(pathlib.Path, sys.argv[1:3])
CLOCK = "com.openrsc.server.util.Clock"
everywhere = [
    (r"System\.currentTimeMillis\(\)", f"{CLOCK}.millis()"),
    (r"System\.nanoTime\(\)", f"{CLOCK}.nanos()"),
    (r"Math\.random\(\)", f"{CLOCK}.DICE.nextDouble()"),
    (r"new Random\(\)", f"{CLOCK}.DICE"),
    (r"Calendar\.getInstance\(\)\.getTimeInMillis\(\)", f"{CLOCK}.millis()"),
    (r"new Date\(\)", f"new Date({CLOCK}.millis())"),
    (r"Instant\.now\(\)", f"Instant.ofEpochMilli({CLOCK}.millis())"),
    (r"LocalDate\.now\(\)", f"{CLOCK}.today()"),
    (r"new HashMap<", "new java.util.LinkedHashMap<"),
    (r"new ConcurrentHashMap<", "new com.openrsc.server.util.OrderedMap<"),
    (r"new HashSet<", "new java.util.LinkedHashSet<"),
    (r"HashMultimap\.create\(\)", "LinkedHashMultimap.create()"),
    (r"\.parallelStream\(\)", ".stream()"),
]
# File, what is there, what it becomes. Each must be there.
places = [
    ("Server.java", "scheduledExecutor.scheduleAtFixedRate(this, 0, 10, TimeUnit.MILLISECONDS);", ""),
    ("Server.java", "serverChannel = bootstrap.bind(new InetSocketAddress(getConfig().SERVER_PORT)).sync();", "if (getConfig() == null) throw new InterruptedException();"),
    ("LoginExecutor.java", "scheduledExecutor.scheduleAtFixedRate(this, 0, 50, TimeUnit.MILLISECONDS);", ""),
    ("net/RSCConnectionHandler.java", "t.start();", ""),
    ("event/rsc/PluginTickEvent.java", "Thread.sleep(1);", "Thread.yield(); if (false) throw new InterruptedException();"),
    ("net/rsc/ClientLimitations.java", "\tClientLimitations(int", "\tpublic ClientLimitations(int"),
    ("net/rsc/ActionSender.java", "\tstatic void sendLogin(", "\tpublic static void sendLogin("),
    ("LoginExecutor.java", "this.genericRequests = ConcurrentHashMap.newKeySet();", "this.genericRequests = new com.openrsc.server.util.OrderedSet<>();"),
    ("LoginExecutor.java", "this.loginRequests = ConcurrentHashMap.newKeySet();", "this.loginRequests = new com.openrsc.server.util.OrderedSet<>();"),
    ("LoginExecutor.java", "this.saveRequests = ConcurrentHashMap.newKeySet();", "this.saveRequests = new com.openrsc.server.util.OrderedSet<>();"),
    ("event/rsc/impl/combat/scripts/CombatScriptLoader.java", "for (final Class<?> c : loader.loadClasses(\"com.openrsc.server.event.rsc.impl.combat.scripts.all\")) {",
     "java.util.List<Class<?>> all = loader.loadClasses(\"com.openrsc.server.event.rsc.impl.combat.scripts.all\");\n\t\tall.sort(java.util.Comparator.comparing(Class::getName));\n\t\tfor (final Class<?> c : all) {"),
    # Which of several scripts goes first is chance in the original. Here it is by name.
    ("plugins/handler/PluginHandler.java", "for (final Class<?> pluginType : loader.getLoadedClasses()) {",
     "loader.getLoadedClasses().sort(java.util.Comparator.comparing(Class::getName));\n"
     # What OpenRSC added to the game, or took from before 203, is left out of the port, as are its commands.
     "\t\tloader.getLoadedClasses().removeIf(c -> c.getName().matches(\".*[.]plugins[.](custom|retro|authentic[.]commands)[.].*\"));\n"
     "\t\tfor (final Class<?> pluginType : loader.getLoadedClasses()) {"),
]

shutil.rmtree(to, ignore_errors=True)
for folder in ("src", "plugins"):
    for file in (server / folder).rglob("*.java"):
        text = file.read_text(encoding="utf-8")
        for old, new in everywhere:
            # The list of free places relies on small numbers coming out sorted.
            if not (file.name == "EntityList.java" and "Concurrent" in old):
                text = re.sub(old, new, text)
        if "LinkedHashMultimap.create()" in text:
            text = text.replace("LinkedLinkedHash", "LinkedHash")
            if "import com.google.common.collect.LinkedHashMultimap;" not in text and "import com.google.common.collect.*;" not in text:
                text = text.replace("\nimport ", "\nimport com.google.common.collect.LinkedHashMultimap;\nimport ", 1)
        name = file.relative_to(server / folder).as_posix().removeprefix("com/openrsc/server/")
        for where, old, new in places:
            if where == name:
                assert old in text, (where, old)
                text = text.replace(old, new)
        out = to / file.relative_to(server)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(text, encoding="utf-8")
(to / "src/com/openrsc/server/util/OrderedMap.java").write_text("""package com.openrsc.server.util;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

/** Goes through its entries in the order they were added. What it hands out is a copy, so changes meanwhile are fine. */
public class OrderedMap<K, V> extends ConcurrentHashMap<K, V> {
    private final Set<K> order = Collections.synchronizedSet(new LinkedHashSet<>());
    @Override public V put(K key, V value) { order.add(key); return super.put(key, value); }
    @Override public V putIfAbsent(K key, V value) { order.add(key); return super.putIfAbsent(key, value); }
    @Override public V remove(Object key) { order.remove(key); return super.remove(key); }
    @Override public void clear() { order.clear(); super.clear(); }
    @Override public Collection<V> values() {
        List<V> all = new ArrayList<>();
        for (K key : new ArrayList<>(order)) all.add(get(key));
        return Collections.unmodifiableList(all);
    }
    @Override public Set<Map.Entry<K, V>> entrySet() {
        Set<Map.Entry<K, V>> all = new LinkedHashSet<>();
        for (K key : new ArrayList<>(order)) all.add(new AbstractMap.SimpleImmutableEntry<>(key, get(key)));
        return Collections.unmodifiableSet(all);
    }
}
""", encoding="utf-8")
(to / "src/com/openrsc/server/util/OrderedSet.java").write_text("""package com.openrsc.server.util;

import java.util.*;

/** Goes through what was in it at the start, in the order it was added, and lets go of each on request. */
public class OrderedSet<T> extends LinkedHashSet<T> {
    @Override public Iterator<T> iterator() {
        Object[] all = new Object[size()];
        int n = 0;
        for (Iterator<T> i = super.iterator(); i.hasNext(); ) all[n++] = i.next();
        return new Iterator<T>() {
            int at = 0;
            @Override public boolean hasNext() { return at < all.length; }
            @SuppressWarnings("unchecked") @Override public T next() { return (T) all[at++]; }
            @Override public void remove() { OrderedSet.this.remove(all[at - 1]); }
        };
    }
}
""", encoding="utf-8")
(to / "src/com/openrsc/server/util/Clock.java").write_text("""package com.openrsc.server.util;

public class Clock {
    public static final java.util.Random DICE = new java.util.Random(1);
    /** 2026-01-05 12:00 UTC, a Monday in no holiday. */
    public static long now = 1767614400000L;
    public static long millis() { return now; }
    public static long nanos() { return now * 1000000L; }
    public static java.time.LocalDate today() {
        return java.time.Instant.ofEpochMilli(now).atZone(java.time.ZoneOffset.UTC).toLocalDate();
    }
}
""", encoding="utf-8")
