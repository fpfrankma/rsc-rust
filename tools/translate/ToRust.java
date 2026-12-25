import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.function.*;
import java.util.stream.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

/**
 * Translates the live part of the original server to Rust.
 *
 * ToRust <server folder> <settings file> <output folder>: writes <output folder>/{server,content} and problems.txt.
 *
 * A Java class becomes a handle to a shared object (crates/rsc-java), a method that can reach "delay" returns a future,
 * and a method that something overrides looks up which one to run.
 */
public class ToRust {
    static final String BASE = Live.BASE;
    static final Set<String> KEYWORDS = Set.of("as", "async", "await", "box", "const", "crate", "dyn", "enum", "extern", "fn", "impl", "in",
        "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "self", "static", "struct", "trait", "type", "unsafe", "use", "where",
        "yield", "try", "gen", "f", "init", "s", "ch", "null", "throw", "missing", "attempt");
    /** Names that every handle has already. */
    static final Set<String> TAKEN = Set.of("of", "create", "same", "is", "up", "cast", "obj", "find", "clone", "is_null", "text", "class", "part", "drop", "order", "name_of", "pointer");
    static final Map<String, Integer> problems = new TreeMap<>();
    static final Set<TypeElement> needed = new LinkedHashSet<>();
    static final Deque<TypeElement> queue = new ArrayDeque<>();
    static final Map<TypeElement, String> names = new HashMap<>();
    static final Set<Element> later = new HashSet<>();
    static final Map<ExecutableElement, Integer> ids = new LinkedHashMap<>();

    public static void main(String[] args) throws Exception {
        Live.analyze(args);
        nameClasses();
        findLater();
        for (TypeElement c : Live.classes) if (root(c)) need(c);
        Map<TypeElement, Map<TypeElement, String>> files = new LinkedHashMap<>();
        while (!queue.isEmpty()) {
            TypeElement c = queue.poll();
            TypeElement top = c;
            while (top.getEnclosingElement().getKind() != ElementKind.PACKAGE) top = above(top);
            files.computeIfAbsent(top, k -> new LinkedHashMap<>()).put(c, new ClassWriter(c).write());
        }
        write(Paths.get(args[2]), files);
    }

    static boolean root(TypeElement c) {
        String name = Live.owner(c);
        if (c.getNestingKind() != NestingKind.TOP_LEVEL || !Live.own(c)) return false;
        return name.startsWith(BASE + "event.rsc.impl.combat.scripts.all.") || Live.script(name)
            || name.startsWith(BASE + "net.rsc.handlers.") && Live.classes.contains(c) && c.getEnclosedElements().stream().anyMatch(Live.live::contains)
            || name.matches(".*(Payload203Parser|Payload203Generator|GameStateUpdater|login\\.LoginRequest|service\\.PlayerService|event\\.custom\\.ShopRestockEvent|model\\.world\\.World|net\\.rsc\\.ActionSender|util\\.MessageFilter|io\\.WorldLoader|database\\.WorldPopulator|constants\\.NpcDrops)");
    }

    static TypeElement above(Element e) {
        do e = e.getEnclosingElement(); while (!(e instanceof TypeElement));
        return (TypeElement) e;
    }

    static void problem(String what) {
        problems.merge(what, 1, Integer::sum);
    }

    // ---- names

    static String snake(String name) {
        if (name.equals(name.toUpperCase()) && name.length() > 1) return safe(name.toLowerCase());
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < name.length(); i++) {
            char c = name.charAt(i);
            boolean start = i > 0 && Character.isUpperCase(c) && out.charAt(out.length() - 1) != '_'
                && (!Character.isUpperCase(name.charAt(i - 1)) || i + 1 < name.length() && Character.isLowerCase(name.charAt(i + 1)));
            if (start) out.append('_');
            out.append(Character.toLowerCase(c));
        }
        return safe(out.toString().replace("$", "_"));
    }

    static String safe(String name) {
        return KEYWORDS.contains(name) ? name + "_" : name;
    }

    static void nameClasses() {
        Map<String, List<TypeElement>> by = new TreeMap<>();
        Map<String, Integer> anonymous = new HashMap<>();
        for (TypeElement c : Live.classes) {
            String name;
            if (c.getNestingKind() == NestingKind.ANONYMOUS) {
                TypeElement of = (TypeElement) types().asElement(c.getInterfaces().isEmpty() ? c.getSuperclass() : c.getInterfaces().get(0));
                TypeElement top = c;
                while (top.getNestingKind() != NestingKind.TOP_LEVEL) top = above(top);
                String start = top.getQualifiedName().toString().replaceAll(".*\\.", "") + of.getSimpleName();
                name = start + anonymous.merge(top.getQualifiedName() + start, 1, Integer::sum);
            } else {
                name = c.getSimpleName().toString();
                for (Element e = c.getEnclosingElement(); e.getKind() != ElementKind.PACKAGE; e = e.getEnclosingElement()) {
                    if (e instanceof TypeElement) name = e.getSimpleName() + name;
                }
            }
            name = Character.toUpperCase(name.charAt(0)) + name.substring(1).replace("_", "");
            by.computeIfAbsent(name, k -> new ArrayList<>()).add(c);
        }
        for (var e : by.entrySet()) {
            List<TypeElement> same = e.getValue().stream().filter(Live::own).collect(Collectors.toList());
            for (int parts = same.size() > 1 || RUST_NAMES.contains(e.getKey()) ? 1 : 0; ; parts++) {
                int n = parts;
                if (same.stream().map(c -> longer(c, e.getKey(), n)).distinct().count() < same.size()) continue;
                for (TypeElement c : e.getValue()) names.put(c, Live.own(c) || same.isEmpty() ? longer(c, e.getKey(), n) : e.getKey());
                break;
            }
        }
    }

    /** A name with the last parts of the package in front. */
    static String longer(TypeElement c, String name, int parts) {
        String[] path = Live.elements.getPackageOf(c).getQualifiedName().toString().split("\\.");
        for (int i = path.length - 1; i >= path.length - parts; i--) name = Character.toUpperCase(path[i].charAt(0)) + path[i].substring(1).replace("_", "") + name;
        return name;
    }

    static final Set<String> RUST_NAMES = Set.of("Option", "Result", "Some", "None", "Ok", "Err", "Box", "String", "Vec", "Default", "Clone", "Drop",
        "List", "Map", "Set", "Object", "Class", "Array", "Field", "Fn", "Copy", "Iterator", "From", "Into");

    static String name(TypeElement c) {
        need(c);
        return names.getOrDefault(c, c.getSimpleName().toString());
    }

    static void need(TypeElement c) {
        if (Live.own(c) && Live.classes.contains(c) && !throwable(c.asType()) && needed.add(c)) queue.add(c);
    }

    // ---- methods

    static Types types() { return Live.types; }

    static List<TypeElement> supers(TypeElement c) {
        return Live.supers(c.asType()).stream().map(t -> (TypeElement) types().asElement(t)).distinct().collect(Collectors.toList());
    }

    static boolean ours(Element e) {
        return Live.owner(e).startsWith(BASE);
    }

    static final Map<ExecutableElement, List<ExecutableElement>> rootsOf = new HashMap<>();

    /** The topmost methods of the server that this one overrides, or itself. */
    static List<ExecutableElement> roots(ExecutableElement m) {
        return rootsOf.computeIfAbsent(m, k -> {
            if (m.getKind() != ElementKind.METHOD || m.getModifiers().contains(Modifier.STATIC) || m.getModifiers().contains(Modifier.PRIVATE)) return List.of(m);
            TypeElement c = (TypeElement) m.getEnclosingElement();
            List<ExecutableElement> found = new ArrayList<>();
            for (TypeElement s : supers(c)) {
                if (!ours(s)) continue;
                for (ExecutableElement o : ElementFilter.methodsIn(s.getEnclosedElements())) {
                    if (o.getSimpleName().equals(m.getSimpleName()) && Live.elements.overrides(m, o, c)) found.add(o);
                }
            }
            List<ExecutableElement> top = found.stream().filter(o -> found.stream().noneMatch(p -> p != o
                && Live.elements.overrides(o, p, (TypeElement) o.getEnclosingElement()))).collect(Collectors.toList());
            return top.isEmpty() ? List.of(m) : top;
        });
    }

    static boolean dispatched(ExecutableElement m) {
        if (m.getKind() != ElementKind.METHOD || m.getModifiers().contains(Modifier.STATIC)) return false;
        return m.getModifiers().contains(Modifier.ABSTRACT) || Live.overriders.getOrDefault(m, Set.of()).stream().anyMatch(Live.live::contains);
    }

    static int id(ExecutableElement root) {
        return ids.computeIfAbsent(root, k -> 100 + ids.size());
    }

    static String idName(ExecutableElement root) {
        id(root);
        return (snake(names.get(above(root))) + "_" + name(root)).toUpperCase();
    }

    static String erased(ExecutableElement m) {
        return m.getParameters().stream().map(p -> types().erasure(p.asType()).toString().replaceAll("[\\w.]*\\.", "").replace("[]", "s")).collect(Collectors.joining("_")).toLowerCase();
    }

    static final Map<ExecutableElement, String> methodNames = new HashMap<>();
    static final Map<String, List<ExecutableElement>> byName = new HashMap<>();

    static String name(ExecutableElement method) {
        ExecutableElement m = roots(method).get(0);
        return methodNames.computeIfAbsent(m, k -> {
            if (byName.isEmpty()) {
                for (TypeElement c : Live.classes) for (Element e : c.getEnclosedElements()) {
                    if (e instanceof ExecutableElement && (Live.live.contains(e) || !Live.own(e))) byName.computeIfAbsent(e.getSimpleName().toString(), x -> new ArrayList<>()).add((ExecutableElement) e);
                }
            }
            boolean constructor = m.getKind() == ElementKind.CONSTRUCTOR;
            TypeElement c = (TypeElement) m.getEnclosingElement();
            Set<String> all = new TreeSet<>(Comparator.comparing((String s) -> s.isEmpty() ? 0 : s.split("_").length).thenComparing(s -> s));
            for (ExecutableElement o : byName.getOrDefault(m.getSimpleName().toString(), List.of())) {
                TypeElement other = (TypeElement) o.getEnclosingElement();
                if (constructor ? other == c : related(c, other)) all.add(erased(o));
            }
            String own = erased(m), base = constructor ? "new" : snake(m.getSimpleName().toString()), taken = TAKEN.contains(base) ? base + "_" : base;
            if (all.size() <= 1 || all.iterator().next().equals(own)) return taken;
            int count = m.getParameters().size();
            if (all.stream().filter(s -> (s.isEmpty() ? 0 : s.split("_").length) == count).count() == 1) return base + "_" + count;
            return base + "_" + own;
        });
    }

    static boolean related(TypeElement a, TypeElement b) {
        TypeMirror x = types().erasure(a.asType()), y = types().erasure(b.asType());
        return types().isSubtype(x, y) || types().isSubtype(y, x);
    }

    /**
     * Only scripts wait. In the engine and in events, "delay" returns at once, because no script is running there. The one
     * method of the engine that a script waits for is sendQuestComplete.
     */
    static boolean mayWait(ExecutableElement m) {
        for (ExecutableElement r : roots(m)) {
            String owner = Live.owner(r).substring(BASE.length());
            if (!owner.startsWith("plugins.") && !owner.equals("event.rsc.PluginTask") && !r.getSimpleName().contentEquals("sendQuestComplete")) return false;
        }
        return true;
    }

    /** Which methods can wait for a later tick. */
    static void findLater() {
        Map<Element, Set<Element>> callers = new HashMap<>();
        Live.calls.forEach((from, all) -> all.forEach(to -> callers.computeIfAbsent(to, k -> new HashSet<>()).add(from)));
        Deque<Element> todo = new ArrayDeque<>();
        Consumer<Element> add = e -> { if (e instanceof ExecutableElement && mayWait((ExecutableElement) e) && later.add(e)) todo.add(e); };
        for (Element e : callers.keySet()) if (Live.title(e).equals("event.rsc.PluginTask.pause(int)")) add.accept(e);
        while (!todo.isEmpty()) {
            Element e = todo.poll();
            if (!(e instanceof ExecutableElement)) continue;
            for (ExecutableElement r : roots((ExecutableElement) e)) {
                add.accept(r);
                for (Element o : Live.overriders.getOrDefault(r, Set.of())) add.accept(o);
            }
            for (Element c : callers.getOrDefault(e, Set.of())) add.accept(c);
        }
        // Everything a trigger starts runs as a script, also when it does not wait.
        for (TypeElement c : Live.classes) if (Live.owner(c).startsWith(BASE + "plugins.triggers.")) {
            for (ExecutableElement m : ElementFilter.methodsIn(c.getEnclosedElements())) if (m.getSimpleName().toString().startsWith("on")) {
                later.add(m);
                later.addAll(Live.overriders.getOrDefault(m, Set.of()));
            }
        }
    }

    // ---- types

    static boolean throwable(TypeMirror t) {
        return t.getKind() == TypeKind.DECLARED && types().isSubtype(types().erasure(t), types().erasure(Live.elements.getTypeElement("java.lang.Throwable").asType()));
    }

    static final Map<String, String> TYPES = new HashMap<>();
    static {
        for (String s : "List ArrayList LinkedList Collection CopyOnWriteArrayList Deque ArrayDeque Queue Iterable ConcurrentLinkedQueue AbstractCollection ImmutableCollection ImmutableList Stack Vector".split(" ")) TYPES.put(s, "List");
        for (String s : "Set HashSet LinkedHashSet ImmutableSet TreeSet".split(" ")) TYPES.put(s, "Set");
        for (String s : "Map HashMap LinkedHashMap TreeMap ConcurrentHashMap ConcurrentMap ImmutableMap SortedMap".split(" ")) TYPES.put(s, "Map");
        for (String s : "Iterator ListIterator".split(" ")) TYPES.put(s, "Iter");
        for (String s : "Integer:i32 Long:i64 Short:i16 Byte:i8 Double:f64 Float:f32 Boolean:bool Character:u16".split(" ")) TYPES.put(s.split(":")[0], "Option<" + s.split(":")[1] + ">");
        for (String s : "AtomicInteger:i32 AtomicBoolean:bool AtomicLong:i64".split(" ")) TYPES.put(s.split(":")[0], "Shared<" + s.split(":")[1] + ">");
        TYPES.put("AtomicReference", "Shared");
        TYPES.put("Entry", "Entry"); TYPES.put("SimpleEntry", "Entry"); TYPES.put("SimpleImmutableEntry", "Entry");
        TYPES.put("String", "Str"); TYPES.put("CharSequence", "Str");
        TYPES.put("Object", "Object"); TYPES.put("Number", "Object"); TYPES.put("Serializable", "Object"); TYPES.put("Comparable", "Object");
        TYPES.put("Class", "ClassRef"); TYPES.put("UUID", "Uuid"); TYPES.put("Void", "()"); TYPES.put("Runnable", "Runnable");
        TYPES.put("LinkedHashMultimap", "Multimap"); TYPES.put("ArrayListMultimap", "Multimap");
    }

    static String type(TypeMirror t) {
        switch (t.getKind()) {
            case BOOLEAN: return "bool";
            case BYTE: return "i8";
            case SHORT: return "i16";
            case CHAR: return "u16";
            case INT: return "i32";
            case LONG: return "i64";
            case FLOAT: return "f32";
            case DOUBLE: return "f64";
            case VOID: case NONE: return "()";
            case ARRAY: return "Array<" + type(((ArrayType) t).getComponentType()) + ">";
            case WILDCARD: {
                WildcardType w = (WildcardType) t;
                return w.getExtendsBound() != null ? type(w.getExtendsBound()) : w.getSuperBound() != null ? type(w.getSuperBound()) : "Object";
            }
            case TYPEVAR: {
                if (t instanceof TypeVariable && ((TypeVariable) t).getUpperBound().getKind() == TypeKind.DECLARED && t.toString().startsWith("capture")) return type(((TypeVariable) t).getUpperBound());
                Element of = ((TypeVariable) t).asElement().getEnclosingElement();
                if (of instanceof TypeElement && !GENERIC.contains(of.getSimpleName().toString())) return type(types().erasure(t));
                return t.toString();
            }
            case INTERSECTION: return type(((IntersectionType) t).getBounds().get(0));
            case NULL: return "Object";
            case DECLARED: break;
            default: problem("type " + t.getKind() + " " + t); return "()";
        }
        if (throwable(t)) return "Throwable";
        if (((DeclaredType) t).asElement().getSimpleName().length() == 0) {
            TypeElement anonymous = (TypeElement) ((DeclaredType) t).asElement();
            if (!ours(((DeclaredType) anonymous.getSuperclass()).asElement()) && anonymous.getInterfaces().isEmpty()) return type(anonymous.getSuperclass());
        }
        DeclaredType d = (DeclaredType) t;
        TypeElement e = (TypeElement) d.asElement();
        if (ours(e)) {
            if (List.of("Opcode").contains(e.getSimpleName().toString())) return "Object";
            if (e.getSimpleName().contentEquals("PlayerList")) return "EntityList<Player>";
            if (e.getSimpleName().contentEquals("CheckedRunnable")) return "Runnable";
            String name = name(e);
            return d.getTypeArguments().isEmpty() || !GENERIC.contains(name) ? name : name + arguments(d);
        }
        String name = Live.owner(e).equals("java.awt.Point") ? "AwtPoint" : TYPES.getOrDefault(e.getSimpleName().toString(), e.getSimpleName().toString());
        if (name.equals("ClassRef") || name.equals("Object") || name.startsWith("Option<")) return name;
        if (d.getTypeArguments().isEmpty() && List.of("List", "Set").contains(name)) return name + "<Object>";
        return name + arguments(d);
    }

    /** Classes of the port that take a type. */
    static final Set<String> GENERIC = Set.of("EntityList");

    static String arguments(DeclaredType d) {
        return d.getTypeArguments().isEmpty() ? "" : "<" + d.getTypeArguments().stream().map(ToRust::type).collect(Collectors.joining(", ")) + ">";
    }

    static TypeMirror unaryPromote(TypeMirror t) {
        TypeKind k = t.getKind();
        return k == TypeKind.BYTE || k == TypeKind.SHORT || k == TypeKind.CHAR ? types().getPrimitiveType(TypeKind.INT) : t;
    }

    static TypeMirror promote(TypeMirror a, TypeMirror b) {
        for (TypeKind k : new TypeKind[] {TypeKind.DOUBLE, TypeKind.FLOAT, TypeKind.LONG}) if (a.getKind() == k || b.getKind() == k) return types().getPrimitiveType(k);
        return types().getPrimitiveType(TypeKind.INT);
    }

    static boolean isEnum(TypeMirror t) {
        return t.getKind() == TypeKind.DECLARED && ((DeclaredType) t).asElement().getKind() == ElementKind.ENUM;
    }

    static boolean copy(TypeMirror t) {
        if (t.getKind().isPrimitive() || t.getKind() == TypeKind.VOID || isEnum(t)) return true;
        String name = t.getKind() == TypeKind.DECLARED ? type(t) : "";
        return name.startsWith("Option<") || name.equals("ClassRef") || name.equals("Uuid");
    }

    static boolean boxed(TypeMirror t) {
        return t.getKind() == TypeKind.DECLARED && type(t).startsWith("Option<");
    }

    static String param(TypeMirror t) {
        return copy(t) ? type(t) : "&" + type(t);
    }

    static boolean isString(TypeMirror t) {
        return t.getKind() == TypeKind.DECLARED && type(t).equals("Str");
    }

    static boolean handle(TypeMirror t) {
        return t.getKind() == TypeKind.DECLARED && ours(((DeclaredType) t).asElement()) && !isEnum(t) && !throwable(t);
    }

    static boolean isObject(TypeMirror t) {
        return type(t).equals("Object");
    }

    static String quote(String s) {
        StringBuilder out = new StringBuilder("\"");
        for (char c : s.toCharArray()) {
            switch (c) {
                case '"': out.append("\\\""); break;
                case '\\': out.append("\\\\"); break;
                case '\n': out.append("\\n"); break;
                case '\r': out.append("\\r"); break;
                case '\t': out.append("\\t"); break;
                default: if (c < 32 || c > 126 && c < 160) out.append(String.format("\\u{%x}", (int) c)); else out.append(c);
            }
        }
        return out.append('"').toString();
    }

    // ---- output

    static boolean content(TypeElement c) {
        return Live.content(Live.owner(c));
    }

    /** The function for a static variable. Java lets a method have the same name. */
    static String fixed(VariableElement f) {
        String name = f.getSimpleName().toString();
        return name + (ElementFilter.methodsIn(above(f).getEnclosedElements()).stream().anyMatch(m -> m.getSimpleName().contentEquals(name)) ? "_static" : "");
    }


    /** The settings that translated code reads, with the values that everything was translated for. */
    /** The settings that are read, by what was translated or by what is written by hand. */
    static java.util.stream.Stream<? extends Element> settings() {
        Element all = Live.elements.getTypeElement(BASE + "ServerConfiguration");
        return java.util.stream.Stream.concat(Live.fields.stream(), all.getEnclosedElements().stream().filter(e -> BY_HAND.contains(e.getSimpleName().toString()))).distinct();
    }
    static final Set<String> BY_HAND = Set.of("MAX_LOGINS_PER_SERVER_PER_TICK", "SHUFFLE_PID_ORDER_INTERVAL", "GAME_TICK", "CONFIG_DIR", "NETWORK_FLOOD_IP_BAN_MINUTES");

    static String configuration() {
        StringBuilder fields = new StringBuilder(), values = new StringBuilder();
        settings().filter(f -> Live.owner(f).equals(BASE + "ServerConfiguration")).sorted(Comparator.comparing(f -> f.getSimpleName().toString())).forEach(f -> {
            String name = f.getSimpleName().toString();
            Object value = Live.all.get(name);
            fields.append("        ").append(snake(name)).append(": ").append(type(f.asType())).append(",\n");
            String text = value == null ? "null()" : value instanceof String ? "s(" + quote((String) value) + ")" : value.toString();
            values.append("        this.f().").append(snake(name)).append(".set(").append(text).append(");\n");
        });
        return "//! The settings, as far as the code still reads them. Written by tools/translate.\n\nuse crate::prelude::*;\n\nclass! {\n    pub ServerConfiguration(ServerConfigurationFields): Obj, \"com.openrsc.server.ServerConfiguration\" [] {\n"
            + fields + "    }\n    methods {\n    }\n}\n\nimpl ServerConfiguration {\n    pub fn new() -> Self {\n        let this = Self::create();\n" + values + "        this\n    }\n}\n";
    }

    /** What starts scripts: for each trigger, how to ask a script whether it wants it and how to run it. */
    static String triggers() {
        StringBuilder rows = new StringBuilder();
        needed.stream().filter(c -> Live.owner(c).startsWith(BASE + "plugins.triggers.")).sorted(Comparator.comparing(c -> c.getSimpleName().toString())).forEach(c -> {
            ExecutableElement block = null, on = null;
            for (ExecutableElement m : ElementFilter.methodsIn(c.getEnclosedElements())) {
                String start = c.getSimpleName().toString().replaceFirst("Trigger$", "");
                if (m.getSimpleName().contentEquals("block" + start)) block = m;
                if (m.getSimpleName().contentEquals("on" + start)) on = m;
            }
            if (block == null || on == null || !ids.containsKey(block) || !ids.containsKey(on)) { problem("trigger " + c); return; }
            rows.append("    Trigger { class: ").append(name(c)).append("::CLASS, on: ").append(quote(on.getSimpleName().toString())).append(", takes: &[")
                .append(on.getParameters().stream().map(p -> type(p.asType()).startsWith("Option") ? quote(type(p.asType())) : quote(p.asType().toString())).collect(Collectors.joining(", ")))
                .append("],\n        block: |it, d| ").append(name(c)).append("::of(it).").append(name(block)).append("(").append(given(block)).append("),\n        run: |it, d| Box::pin(async move { ")
                .append(name(c)).append("::of(&it).").append(name(on)).append("(").append(given(on)).append(").await }) },\n");
        });
        String combat = needed.stream().filter(c -> Live.owner(c).startsWith(BASE + "event.rsc.impl.combat.scripts.all.") && c.getNestingKind() == NestingKind.TOP_LEVEL)
            .sorted(Comparator.comparing(c -> c.getQualifiedName().toString())).map(c -> "        " + name(c) + "::new().up(),\n").collect(Collectors.joining());
        return "//! The things that start scripts. Written by tools/translate.\n\nuse crate::prelude::*;\n\npub static TRIGGERS: &[Trigger] = &[\n" + rows + "];\n\npub fn combat_scripts() -> Vec<Obj> {\n    vec![\n" + combat + "    ]\n}\n";
    }

    /** How to fill in the fields of the definitions by the names that the original's files use. */
    static String definitions() {
        StringBuilder out = new StringBuilder("//! The definitions' fields by the names in the original's files. Written by tools/translate.\n\nuse crate::prelude::*;\n");
        needed.stream().filter(c -> c.getKind() == ElementKind.CLASS && Live.owner(c).matches("com\\.openrsc\\.server\\.(external\\.\\w*(?<!Skill)Def(?!inition)|external\\.ItemHerbSecond|external\\.TelePoint|model\\.(Tele)?Point).*")).sorted(Comparator.comparing(ToRust::name)).forEach(c -> {
            String all = ElementFilter.fieldsIn(c.getEnclosedElements()).stream().filter(f -> Live.fields.contains(f) && !f.getModifiers().contains(Modifier.STATIC) && !type(f.asType()).equals("SkillSuccessRate"))
                .map(f -> "            " + quote(f.getSimpleName().toString()) + " => self.f()." + snake(f.getSimpleName().toString()) + ".set(value.get()),\n").collect(Collectors.joining());
            out.append("\nimpl Fill for ").append(name(c)).append(" {\n    fn fill(&self, name: &str, value: &Xml) {\n        match name {\n").append(all).append("            _ => (**self).fill(name, value),\n        }\n    }\n}\nfrom_xml!(").append(name(c)).append(");\n");
        });
        return out.toString();
    }

    static String given(ExecutableElement m) {
        List<String> all = new ArrayList<>();
        for (int i = 0; i < m.getParameters().size(); i++) {
            TypeMirror t = m.getParameters().get(i).asType();
            all.add((copy(t) ? "" : "&") + "d[" + i + "].cast()");
        }
        return String.join(", ", all);
    }

    static void write(Path to, Map<TypeElement, Map<TypeElement, String>> files) throws IOException {
        for (String crate : new String[] {"server", "content"}) {
            Path root = to.resolve(crate);
            if (Files.exists(root)) try (Stream<Path> old = Files.walk(root)) { old.sorted(Comparator.reverseOrder()).map(Path::toFile).forEach(File::delete); }
            Files.createDirectories(root);
            Map<Path, Set<String>> modules = new TreeMap<>();
            List<TypeElement> tops = files.keySet().stream().filter(c -> content(c) == crate.equals("content")).sorted(Comparator.comparing(c -> c.getQualifiedName().toString())).collect(Collectors.toList());
            for (TypeElement top : tops) {
                String full = top.getQualifiedName().toString().substring(BASE.length());
                if (crate.equals("content")) full = full.replaceFirst("^plugins\\.(authentic\\.)?", "");
                String[] parts = full.split("\\.");
                Path at = root;
                for (int i = 0; i < parts.length - 1; i++) {
                    modules.computeIfAbsent(at, k -> new TreeSet<>()).add(snake(parts[i]) + "/");
                    at = at.resolve(snake(parts[i]));
                }
                String file = snake(parts[parts.length - 1]);
                if (modules.getOrDefault(at, Set.of()).contains(file + "/")) file += "_class";
                modules.computeIfAbsent(at, k -> new TreeSet<>()).add(file);
                Files.createDirectories(at);
                StringBuilder out = new StringBuilder("// Translated from " + top.getQualifiedName() + " by tools/translate. Do not edit.\n\nuse crate::prelude::*;\n");
                files.get(top).values().forEach(out::append);
                Files.writeString(at.resolve(file + ".rs"), out.toString());
            }
            for (var e : modules.entrySet()) {
                StringBuilder out = new StringBuilder();
                for (String m : e.getValue()) {
                    String name = m.replace("/", "");
                    out.append("mod ").append(name).append(";\npub use ").append(name).append("::*;\n");
                }
                Files.writeString(e.getKey().resolve("mod.rs"), out.toString());
            }
        }
        StringBuilder out = new StringBuilder("//! A number for each method that something overrides. Written by tools/translate.\n\n");
        ids.forEach((m, id) -> out.append("pub const ").append(idName(m)).append(": u32 = ").append(id).append(";\n"));
        Files.writeString(to.resolve("server/ids.rs"), out.toString());
        List<String> scripts = needed.stream().filter(c -> content(c) && root(c) && c.getKind() == ElementKind.CLASS && !c.getModifiers().contains(Modifier.ABSTRACT)
            && supers(c).stream().anyMatch(s -> Live.owner(s).startsWith(BASE + "plugins."))).sorted(Comparator.comparing(c -> Live.elements.getBinaryName(c).toString())).map(ToRust::name).collect(Collectors.toList());
        Files.writeString(to.resolve("content/scripts.rs"), "// Every script, by its full name in the original. Written by tools/translate.\n\nuse crate::prelude::*;\n\npub fn scripts() -> Vec<Obj> {\n    vec![\n"
            + scripts.stream().map(s -> "        " + s + "::new().obj_ref().clone(),\n").collect(Collectors.joining()) + "    ]\n}\n");
        Files.writeString(to.resolve("server/server_configuration.rs"), configuration());
        Files.writeString(to.resolve("server/trigger_table.rs"), triggers());
        Files.writeString(to.resolve("server/definitions.rs"), definitions());
        Live.write(to.resolve("problems.txt"), problems);
        System.out.println(needed.size() + " classes, " + problems.values().stream().mapToInt(i -> i).sum() + " problems");
        // What the hand-written part has to offer.
        Map<String, Set<String>> native_ = new TreeMap<>();
        Live.calls.forEach((from, all) -> {
            if (from == null || !Live.own(from) || !(from.getEnclosingElement() instanceof TypeElement) || !needed.contains(above(from))) return;
            for (Element e : all) if (ours(e) && !Live.own(e) && e instanceof ExecutableElement) {
                ExecutableElement m = (ExecutableElement) e;
                native_.computeIfAbsent(names.get(above(e)), k -> new TreeSet<>()).add("    pub fn " + name(m) + "(" + (ClassWriter.isStatic(m) || m.getKind() == ElementKind.CONSTRUCTOR ? ClassWriter.signature(m, true).replaceFirst("^, ", "") : "&self" + ClassWriter.signature(m, true)) + ")" + (m.getKind() == ElementKind.CONSTRUCTOR ? " -> Self" : ClassWriter.returns(m)));
            }
        });
        for (Element f : Live.fields) if (!Live.own(f)) native_.computeIfAbsent(names.get(above(f)), k -> new TreeSet<>()).add("    " + f.getSimpleName() + ": " + type(f.asType()));
        Files.write(to.resolve("native.txt"), native_.entrySet().stream().map(e -> e.getKey() + "\n" + String.join("\n", e.getValue())).collect(Collectors.toList()));
        Live.calls.forEach((from, all) -> all.stream().filter(later::contains).forEach(e -> {
            if (from != null && !Live.owner(from).contains(".plugins.")) System.out.println("  " + Live.title(from) + (later.contains(from) ? " waits for " : " does not wait for ") + Live.title(e));
        }));
    }
}
