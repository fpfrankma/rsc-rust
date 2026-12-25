import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.io.*;
import java.lang.reflect.Field;
import java.nio.file.*;
import java.util.*;
import java.util.stream.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;
import javax.tools.*;

/**
 * Finds what the original server can reach with the authentic settings and a revision 203 client, so that only that gets
 * ported.
 *
 * Live <server folder> <settings file> <output folder>
 *
 * Also writes what is left of each class to <output folder>/src, with the settings filled in and the dead branches gone:
 * the easiest way to read the original.
 */
public class Live {
    static final String BASE = "com.openrsc.server.";
    static final int CLIENT = 203;
    /** Classes that the port has its own version of. Nothing inside them counts. */
    static final java.util.regex.Pattern NATIVE = java.util.regex.Pattern.compile(
        "(Server|ServerConfiguration|LoginExecutor|database\\.(?!GameDatabase$|struct|WorldPopulator).*|login\\.(CharacterCreateRequest|RecoveryAttemptRequest|ISAACCipher).*|net\\.(?!rsc|RSCPacketFilter).*|net\\.rsc\\.(LoginPacketHandler|ActionSender\\$Never|generators.*(?<!Payload203Generator)|parsers.*(?<!Payload203Parser))"
        + "|avatargenerator\\..*|content\\.(market|clan|party|achievement)\\..*|util\\.(PersistenceManager|PlayerList|SimpleSubscriber|SystemUtil|LogUtil|EntityList|IPTracker|ThreadSafeIPTracker|NamedThreadFactory|languages\\.I18N.*)"
        + "|net\\.rsc\\.Crypto|util\\.rsc\\.(CaptchaGenerator|StringEncryption|AppearanceRetroConverter|Crypto)|io\\.(?!WorldLoader).*|event\\.rsc\\.(PluginTask|PluginTickEvent|handler\\.GameTickEventStore.*)"
        + "|plugins\\.handler\\..*|plugins\\.io\\..*|plugins\\.custom\\..*|plugins\\.retro\\..*|service\\.PcapLoggerService|content\\.Discord.*)");
    /** What the hand-written part calls. */
    static final java.util.regex.Pattern ROOTS = java.util.regex.Pattern.compile(
        "(constants\\.(Constants\\.Constants|NpcDrops\\.(NpcDrops|load))|model\\.world\\.region\\.RegionManager\\.(RegionManager|load)|model\\.world\\.World\\.(registerQuest|registerMiniGame|getShops|addSceneryLoc|processGlobalMessageQueue)"
        + "|GameStateUpdater\\.\\w*|login\\.LoginRequest\\.(LoginRequest|processInternal)|service\\.PlayerService\\.loadPlayer|service\\.PlayerService\\.PlayerService|database\\.GameDatabase\\.(createPlayer|playerExists)|util\\.PidShuffler\\.init"
        + "|net\\.rsc\\.ActionSender\\.sendLogin|net\\.rsc\\.ClientLimitations\\.ClientLimitations|external\\.EntityHandler\\.(EntityHandler|load)|io\\.WorldLoader\\.(WorldLoader|loadWorld)|database\\.WorldPopulator\\.(WorldPopulator|populateWorld)|net\\.RSCPacketFilter\\.(RSCPacketFilter|ipBanHost|shouldAllowPacket|shouldAllowConnection|removeConnection)|event\\.rsc\\.handler\\.GameEventHandler\\.(GameEventHandler|cleanupEvents|processNonPlayerEvents|runPlayerEvents)"
        + "|model\\.entity\\.player\\.Player\\.(processTick|processLogout|sendUpdates|setSleepword|addToPacketQueue|unregister|updateQuestStage|teleport|setInitialLocation|setClientVersion|setClientLimitations|setChangingAppearance)|constants\\.AppearanceId\\.maximumAnimationSprite|util\\.MessageFilter\\.loadGoodAndBad\\w*|util\\.rsc\\.StringUtil\\.loadJag.*|event\\.rsc\\.impl\\.combat\\.scripts\\.(all\\.\\w+\\.\\w+|CombatScriptLoader\\..*)"
        + "|model\\.entity\\.Entity\\.setIndex|login\\.LoginExecutorProcess\\.process|model\\.entity\\.player\\.Player\\.getLastExecutedWalkToAction|model\\.container\\.(ItemStatus\\.getDurability|Item\\.setItemId)"
        + "|util\\.UsernameChange\\w*\\.getById|\\w+(\\.\\w+)*\\.UsernameChangeType\\.getById|database\\.struct\\.(\\w+)\\.\\w+|event\\.custom\\.ShopRestockEvent\\.ShopRestockEvent|plugins\\.AbstractRegistrar\\.init)\\(.*");
    /** Hand-written methods that call the same things as the original. */
    static final java.util.regex.Pattern BRIDGE = java.util.regex.Pattern.compile("(Server\\.(run|guardPlayer)|plugins\\.handler\\.PluginHandler\\.(initPlugins|handlePlugin|invokePluginAction)|event\\.rsc\\.PluginTask\\.(PluginTask|registerPluginThread|unregisterPluginThread)|util\\.languages\\.I18NService\\.resolveBundle)\\(.*");
    /** Settings that stay a choice in the port. */
    static final Set<String> OPEN = Set.of("MEMBER_WORLD", "SERVER_NAME", "SERVER_NAME_WELCOME", "WELCOME_TEXT", "WORLD_NUMBER",
        "MAX_PLAYERS", "SERVER_PORT", "DB_NAME");

    static Trees trees;
    static Types types;
    static Elements elements;
    static final Map<String, Object> settings = new TreeMap<>();
    /** The same with the ones that stay a choice and the texts. */
    static final Map<String, Object> all = new TreeMap<>();
    static final Map<Element, Set<Element>> overriders = new HashMap<>();
    static final Set<Element> live = new LinkedHashSet<>();
    static final Deque<Element> todo = new ArrayDeque<>();
    /** What is used from outside the server: Java's own classes and the libraries. */
    static final Map<String, Integer> outside = new TreeMap<>();
    /** How often scripts use each engine method. */
    static final Map<String, Integer> wanted = new TreeMap<>();
    static final Map<String, Integer> used = new TreeMap<>();
    /** Fields that live code touches. */
    static final Set<Element> fields = new LinkedHashSet<>();

    public static void main(String[] args) throws Exception {
        analyze(args);
        report(Paths.get(args[2]));
    }

    static final List<TypeElement> classes = new ArrayList<>();
    static final Map<TypeElement, TreePath> paths = new HashMap<>();

    static void analyze(String[] args) throws Exception {
        Path server = Paths.get(args[0]);
        readSettings(args[1]);
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        StandardJavaFileManager files = compiler.getStandardFileManager(null, null, null);
        List<File> sources = new ArrayList<>();
        for (String folder : new String[] {"src", "plugins"}) {
            try (Stream<Path> all = Files.walk(server.resolve(folder))) {
                all.filter(p -> p.toString().endsWith(".java")).map(Path::toFile).forEach(sources::add);
            }
        }
        String classpath = Files.list(server.resolve("lib")).map(Path::toString).collect(Collectors.joining(File.pathSeparator));
        JavacTask task = (JavacTask) compiler.getTask(null, files, d -> {
            if (d.getKind() == Diagnostic.Kind.ERROR) System.err.println(d);
        }, List.of("-cp", classpath, "-proc:none", "-nowarn", "-encoding", "UTF-8"), null, files.getJavaFileObjectsFromFiles(sources));
        trees = Trees.instance(task);
        types = task.getTypes();
        elements = task.getElements();
        List<CompilationUnitTree> units = new ArrayList<>();
        task.parse().forEach(units::add);
        for (Element e : task.analyze()) if (e instanceof TypeElement) collect((TypeElement) e, classes);
        // Classes without a name are only found by looking inside the methods.
        for (CompilationUnitTree unit : units) {
            new TreePathScanner<Void, Void>() {
                @Override public Void visitClass(ClassTree tree, Void v) {
                    Element e = trees.getElement(getCurrentPath());
                    if (e instanceof TypeElement && !classes.contains(e)) classes.add((TypeElement) e);
                    if (e instanceof TypeElement) paths.put((TypeElement) e, getCurrentPath());
                    return super.visitClass(tree, v);
                }
            }.scan(unit, null);
        }
        for (TypeElement type : classes) for (ExecutableElement method : ElementFilter.methodsIn(type.getEnclosedElements())) {
            for (TypeMirror above : supers(type.asType())) {
                for (ExecutableElement other : ElementFilter.methodsIn(((DeclaredType) above).asElement().getEnclosedElements())) {
                    if (method.getSimpleName().equals(other.getSimpleName()) && elements.overrides(method, other, type)) {
                        overriders.computeIfAbsent(other, k -> new LinkedHashSet<>()).add(method);
                    }
                }
            }
        }
        for (TypeElement type : classes) {
            String name = type.getQualifiedName().toString();
            boolean script = script(name);
            boolean handler = name.startsWith(BASE + "net.rsc.handlers.") && !name.matches(".*(BlackHole|ClientDebug|InterfaceOption).*");
            for (Element e : type.getEnclosedElements()) {
                String method = e.getSimpleName().toString();
                if (e instanceof ExecutableElement && (ROOTS.matcher(title(e)).lookingAt() || BRIDGE.matcher(title(e)).matches()) || script && e instanceof ExecutableElement || handler && method.equals("process")
                    || name.equals(BASE + "Server") && method.equals("run")
                    || name.equals(BASE + "net.rsc.LoginPacketHandler") && method.equals("processLogin")
                    || name.matches(".*Payload203(Parser|Generator)") && e instanceof ExecutableElement) reach(e);
            }
        }
        while (!todo.isEmpty()) look(todo.poll());
    }

    static void readSettings(String file) throws Exception {
        Class<?> type = Class.forName(BASE + "ServerConfiguration");
        Object config = type.getDeclaredConstructor().newInstance();
        var init = type.getDeclaredMethod("initConfig", String.class);
        init.setAccessible(true);
        init.invoke(config, file);
        for (Field f : type.getDeclaredFields()) {
            f.setAccessible(true);
            Object value = f.get(config);
            all.put(f.getName(), value);
            if (!OPEN.contains(f.getName()) && (value instanceof Boolean || value instanceof Integer || value instanceof Double)) {
                settings.put(f.getName(), value);
            }
        }
    }

    static void collect(TypeElement type, List<TypeElement> to) {
        to.add(type);
        for (TypeElement inner : ElementFilter.typesIn(type.getEnclosedElements())) collect(inner, to);
    }

    static Set<TypeMirror> supers(TypeMirror type) {
        Set<TypeMirror> all = new LinkedHashSet<>();
        for (TypeMirror t : types.directSupertypes(type)) {
            all.add(t);
            all.addAll(supers(t));
        }
        return all;
    }

    static void reach(Element method) {
        if (live.add(method)) todo.add(method);
        for (Element other : overriders.getOrDefault(method, Set.of())) if (live.add(other)) todo.add(other);
    }

    static String owner(Element e) {
        while (!(e instanceof TypeElement) || ((TypeElement) e).getNestingKind() == NestingKind.ANONYMOUS
            || ((TypeElement) e).getNestingKind() == NestingKind.LOCAL) e = e.getEnclosingElement();
        return ((TypeElement) e).getQualifiedName().toString();
    }

    static String title(Element e) {
        return owner(e).replace(BASE, "") + "." + e;
    }

    /** What an expression always is in the port, or null if that depends. */
    static Object constant(TreePath path) {
        Tree tree = path.getLeaf();
        java.util.function.Function<Tree, Object> of = t -> constant(new TreePath(path, t));
        if (tree instanceof LiteralTree) return ((LiteralTree) tree).getValue();
        if (tree instanceof ParenthesizedTree) return of.apply(((ParenthesizedTree) tree).getExpression());
        if (tree instanceof UnaryTree) {
            Object value = of.apply(((UnaryTree) tree).getExpression());
            if (value instanceof Boolean && tree.getKind() == Tree.Kind.LOGICAL_COMPLEMENT) return !(Boolean) value;
            if (value instanceof Integer && tree.getKind() == Tree.Kind.UNARY_MINUS) return -(Integer) value;
            return null;
        }
        if (tree instanceof BinaryTree && ((BinaryTree) tree).getRightOperand().getKind() == Tree.Kind.NULL_LITERAL) {
            // There are no parties and no clans.
            boolean never = ((BinaryTree) tree).getLeftOperand().toString().matches(".*\\b(getParty|getClan|getDiscordService|getMarket)\\(\\)");
            if (!never) return null;
            return tree.getKind() == Tree.Kind.EQUAL_TO;
        }
        if (tree instanceof BinaryTree) {
            Object a = of.apply(((BinaryTree) tree).getLeftOperand()), b = of.apply(((BinaryTree) tree).getRightOperand());
            switch (tree.getKind()) {
                case CONDITIONAL_AND:
                    if (Boolean.FALSE.equals(a) || Boolean.FALSE.equals(b)) return false;
                    return Boolean.TRUE.equals(a) && Boolean.TRUE.equals(b) ? true : null;
                case CONDITIONAL_OR:
                    if (Boolean.TRUE.equals(a) || Boolean.TRUE.equals(b)) return true;
                    return Boolean.FALSE.equals(a) && Boolean.FALSE.equals(b) ? false : null;
                default:
            }
            if (a == null || b == null) return null;
            if (a instanceof Integer && b instanceof Integer) {
                int x = (Integer) a, y = (Integer) b;
                switch (tree.getKind()) {
                    case EQUAL_TO: return x == y;
                    case NOT_EQUAL_TO: return x != y;
                    case LESS_THAN: return x < y;
                    case LESS_THAN_EQUAL: return x <= y;
                    case GREATER_THAN: return x > y;
                    case GREATER_THAN_EQUAL: return x >= y;
                    case PLUS: return x + y;
                    case MINUS: return x - y;
                    case MULTIPLY: return x * y;
                    default: return null;
                }
            }
            if (tree.getKind() == Tree.Kind.EQUAL_TO) return a.equals(b);
            if (tree.getKind() == Tree.Kind.NOT_EQUAL_TO) return !a.equals(b);
            return null;
        }
        Element e = trees.getElement(path);
        if (e instanceof VariableElement) {
            if (owner(e).equals(BASE + "ServerConfiguration") && e.getKind() == ElementKind.FIELD) return settings.get(e.getSimpleName().toString());
            Object value = ((VariableElement) e).getConstantValue();
            return value instanceof Boolean || value instanceof Integer ? value : null;
        }
        if (tree instanceof MethodInvocationTree && e != null && e.getSimpleName().contentEquals("isPayloadCorrectInstance")) return true;
        if (tree instanceof MethodInvocationTree && e != null && owner(e).startsWith(BASE + "plugins.custom.")) {
            // Nobody has started any of the custom content.
            TypeKind kind = ((ExecutableElement) e).getReturnType().getKind();
            return kind == TypeKind.BOOLEAN ? (Object) false : kind == TypeKind.INT ? (Object) 0 : null;
        }
        if (tree instanceof MethodInvocationTree && e != null && owner(e).equals(BASE + "model.entity.player.Player")) {
            String name = e.getSimpleName().toString();
            if (name.equals("getClientVersion")) return CLIENT;
            if (name.equals("isUsingCustomClient") || name.equals("isUsingClientBeforeQP") || name.equals("isUsingAndroidClient")) return false;
            if (name.equals("isIronMan") || name.equals("isOneXp") || name.equals("getHideOnline")) return name.equals("getHideOnline") ? (Object) 0 : (Object) false;
            if (name.matches("isUsing\\d+CompatibleClient")) return name.contains(String.valueOf(CLIENT));
        }
        return null;
    }

    /** Whether nothing after this statement runs. */
    static boolean leaves(TreePath path) {
        Tree tree = path.getLeaf();
        if (tree instanceof ReturnTree || tree instanceof ThrowTree || tree instanceof BreakTree || tree instanceof ContinueTree) return true;
        if (tree instanceof BlockTree) return ((BlockTree) tree).getStatements().stream().anyMatch(s -> leaves(new TreePath(path, s)));
        if (tree instanceof IfTree) {
            IfTree t = (IfTree) tree;
            Object c = constant(new TreePath(path, t.getCondition()));
            boolean then = leaves(new TreePath(path, t.getThenStatement()));
            boolean other = t.getElseStatement() != null && leaves(new TreePath(path, t.getElseStatement()));
            return Boolean.TRUE.equals(c) ? then : Boolean.FALSE.equals(c) ? other : then && other;
        }
        return false;
    }

    static boolean own(Element e) {
        String name = owner(e);
        return name.startsWith(BASE) && !NATIVE.matcher(name.substring(BASE.length())).matches();
    }

    /** Goes through code without its dead branches. */
    static class Walk extends TreePathScanner<Void, Void> {
        @Override public Void visitIf(IfTree tree, Void v) {
            Object c = constant(new TreePath(getCurrentPath(), tree.getCondition()));
            if (c == null) return super.visitIf(tree, v);
            return (Boolean) c ? scan(tree.getThenStatement(), v) : scan(tree.getElseStatement(), v);
        }
        @Override public Void visitConditionalExpression(ConditionalExpressionTree tree, Void v) {
            Object c = constant(new TreePath(getCurrentPath(), tree.getCondition()));
            if (c == null) return super.visitConditionalExpression(tree, v);
            return scan((Boolean) c ? tree.getTrueExpression() : tree.getFalseExpression(), v);
        }
        @Override public Void visitBinary(BinaryTree tree, Void v) {
            return constant(getCurrentPath()) != null ? null : super.visitBinary(tree, v);
        }
        @Override public Void visitBlock(BlockTree tree, Void v) {
            for (StatementTree s : tree.getStatements()) {
                scan(s, v);
                if (leaves(new TreePath(getCurrentPath(), s))) break;
            }
            return null;
        }
    }

    /** Which methods and constructors each one calls. Code in a class without a name counts for that class's own methods. */
    static final Map<Element, Set<Element>> calls = new LinkedHashMap<>();

    static Element caller(TreePath path) {
        for (TreePath p = path; p != null; p = p.getParentPath()) {
            if (p.getLeaf() instanceof MethodTree || p.getLeaf() instanceof VariableTree && p.getParentPath().getLeaf() instanceof ClassTree) return trees.getElement(p);
        }
        return null;
    }

    static final Map<String, Integer> features = new TreeMap<>();
    static final Map<String, Integer> library = new TreeMap<>();

    static final Set<Element> blocks = new HashSet<>();

    static void look(Element method) {
        TreePath at = trees.getPath(method);
        if (!own(method) && !BRIDGE.matcher(title(method)).matches()) return;
        if (at == null && paths.containsKey(method.getEnclosingElement()) && trees.getTree(method) != null) at = new TreePath(paths.get(method.getEnclosingElement()), trees.getTree(method));
        if (at == null) return;
        // The blocks that run with the first use of a class or with every new object.
        if (method.getEnclosingElement() instanceof TypeElement && blocks.add(method.getEnclosingElement())) {
            TreePath of = paths.get(method.getEnclosingElement());
            if (of != null) for (Tree member : ((ClassTree) of.getLeaf()).getMembers()) if (member instanceof BlockTree) scan(new TreePath(of, member), method);
        }
        scan(at, method);
    }

    /** Whether a class says what happens in the world. */
    static boolean content(String name) {
        return name.startsWith(BASE + "plugins.authentic.") || name.startsWith(BASE + "plugins.shared.");
    }
    static boolean script(String name) {
        return content(name) && !name.contains(".commands.") && !name.contains(".retro.");
    }

    static void scan(TreePath at, Element method) {
        boolean script = content(owner(method));
        new Walk() {
            @Override public Void scan(Tree tree, Void v) {
                if (tree != null) features.merge(tree.getKind().toString(), 1, Integer::sum);
                return super.scan(tree, v);
            }
            @Override public Void visitMethodInvocation(MethodInvocationTree tree, Void v) {
                if (constant(getCurrentPath()) != null) return null;
                use(trees.getElement(getCurrentPath()));
                return super.visitMethodInvocation(tree, v);
            }
            @Override public Void visitNewClass(NewClassTree tree, Void v) {
                use(trees.getElement(getCurrentPath()));
                return super.visitNewClass(tree, v);
            }
            @Override public Void visitMemberReference(MemberReferenceTree tree, Void v) {
                use(trees.getElement(getCurrentPath()));
                return super.visitMemberReference(tree, v);
            }
            @Override public Void visitIdentifier(IdentifierTree tree, Void v) {
                touch(trees.getElement(getCurrentPath()));
                return super.visitIdentifier(tree, v);
            }
            @Override public Void visitMemberSelect(MemberSelectTree tree, Void v) {
                touch(trees.getElement(getCurrentPath()));
                return super.visitMemberSelect(tree, v);
            }
            void touch(Element e) {
                if (e != null && e.getKind().isField() && owner(e).startsWith(BASE) && fields.add(e)) todo.add(e);
            }
            void use(Element e) {
                if (e == null) return;
                calls.computeIfAbsent(caller(getCurrentPath()), k -> new LinkedHashSet<>()).add(e);
                String name = title(e);
                if (!own(e)) library.merge(name, 1, Integer::sum);
                if (!owner(e).startsWith(BASE)) {
                    if (script) outside.merge(name, 1, Integer::sum);
                    return;
                }
                used.merge(name, 1, Integer::sum);
                if (script && !content(owner(e))) wanted.merge(name, 1, Integer::sum);
                reach(e);
                // An object of an own class may be called back by anything.
                if (e.getKind() == ElementKind.CONSTRUCTOR) {
                    for (Element member : e.getEnclosingElement().getEnclosedElements()) {
                        if (member instanceof ExecutableElement && overriders.values().stream().anyMatch(s -> s.contains(member))) reach(member);
                    }
                }
            }
        }.scan(at, null);
    }

    static int[] range(TreePath path) {
        SourcePositions where = trees.getSourcePositions();
        return new int[] {(int) where.getStartPosition(path.getCompilationUnit(), path.getLeaf()), (int) where.getEndPosition(path.getCompilationUnit(), path.getLeaf())};
    }

    /** The source of something without its dead branches. */
    static String render(TreePath path) {
        int[] all = range(path);
        TreeMap<Integer, Object[]> edits = new TreeMap<>();
        new TreePathScanner<Void, Void>() {
            void put(TreePath what, String text) {
                int[] at = range(what);
                if (at[0] >= 0 && at[1] >= at[0]) edits.put(at[0], new Object[] {at[1], text});
            }
            @Override public Void scan(Tree tree, Void v) {
                if (tree instanceof ExpressionTree && !(tree instanceof LiteralTree)) {
                    TreePath here = new TreePath(getCurrentPath(), tree);
                    Object value = constant(here);
                    boolean minus = tree instanceof UnaryTree && ((UnaryTree) tree).getExpression() instanceof LiteralTree;
                    if (value != null && !(getCurrentPath().getLeaf() instanceof CaseTree) && !minus) {
                        // Keep the names of fixed numbers.
                        if (value instanceof Boolean || trees.getElement(here) == null || !(trees.getElement(here).getKind().isField()) || owner(trees.getElement(here)).endsWith("ServerConfiguration")) put(here, value.toString());
                        return null;
                    }
                }
                return super.scan(tree, v);
            }
            @Override public Void visitIf(IfTree tree, Void v) {
                Object c = constant(new TreePath(getCurrentPath(), tree.getCondition()));
                if (c == null) return super.visitIf(tree, v);
                StatementTree kept = (Boolean) c ? tree.getThenStatement() : tree.getElseStatement();
                put(getCurrentPath(), kept == null ? ";" : render(new TreePath(getCurrentPath(), kept)));
                return null;
            }
            @Override public Void visitConditionalExpression(ConditionalExpressionTree tree, Void v) {
                Object c = constant(new TreePath(getCurrentPath(), tree.getCondition()));
                if (c == null) return super.visitConditionalExpression(tree, v);
                put(getCurrentPath(), render(new TreePath(getCurrentPath(), (Boolean) c ? tree.getTrueExpression() : tree.getFalseExpression())));
                return null;
            }
            @Override public Void visitBinary(BinaryTree tree, Void v) {
                // "true && x" is x, "false || x" is x.
                boolean and = tree.getKind() == Tree.Kind.CONDITIONAL_AND, or = tree.getKind() == Tree.Kind.CONDITIONAL_OR;
                if (and || or) {
                    TreePath a = new TreePath(getCurrentPath(), tree.getLeftOperand()), b = new TreePath(getCurrentPath(), tree.getRightOperand());
                    if (Boolean.valueOf(and).equals(constant(a))) { put(getCurrentPath(), render(b)); return null; }
                    if (Boolean.valueOf(and).equals(constant(b))) { put(getCurrentPath(), render(a)); return null; }
                }
                return super.visitBinary(tree, v);
            }
            @Override public Void visitBlock(BlockTree tree, Void v) {
                boolean dead = false;
                for (StatementTree s : tree.getStatements()) {
                    TreePath here = new TreePath(getCurrentPath(), s);
                    if (dead) put(here, ""); else scan(s, v);
                    dead |= leaves(here);
                }
                return null;
            }
        }.scan(path, null);
        String source;
        try { source = path.getCompilationUnit().getSourceFile().getCharContent(true).toString(); } catch (IOException e) { throw new UncheckedIOException(e); }
        StringBuilder out = new StringBuilder();
        int at = all[0];
        for (var edit : edits.entrySet()) {
            if (edit.getKey() < at) continue;
            out.append(source, at, edit.getKey()).append(edit.getValue()[1]);
            at = (Integer) edit.getValue()[0];
        }
        return out.append(source, at, all[1]).toString();
    }

    static long lines(Element e) {
        TreePath at = trees.getPath(e);
        if (at == null) return 0;
        SourcePositions where = trees.getSourcePositions();
        LineMap map = at.getCompilationUnit().getLineMap();
        long from = where.getStartPosition(at.getCompilationUnit(), at.getLeaf()), to = where.getEndPosition(at.getCompilationUnit(), at.getLeaf());
        return from < 0 || to < 0 ? 0 : map.getLineNumber(to) - map.getLineNumber(from) + 1;
    }

    static void report(Path to) throws IOException {
        Files.createDirectories(to);
        Map<String, List<Element>> byClass = new TreeMap<>();
        for (Element e : live) if (lines(e) > 0) byClass.computeIfAbsent(owner(e).replace(BASE, ""), k -> new ArrayList<>()).add(e);
        try (PrintWriter out = new PrintWriter(to.resolve("live.txt").toFile(), "UTF-8")) {
            byClass.forEach((name, list) -> {
                out.println(name + "\t" + list.stream().mapToLong(Live::lines).sum());
                for (Element e : list) out.println("\t" + lines(e) + "\t" + used.getOrDefault(title(e), 0) + "\t" + e);
            });
        }
        for (File old : Optional.ofNullable(to.resolve("src").toFile().listFiles()).orElse(new File[0])) old.delete();
        Files.createDirectories(to.resolve("src"));
        Map<String, StringBuilder> left = new TreeMap<>();
        Stream.concat(fields.stream(), live.stream()).forEach(e -> {
            TreePath at = trees.getPath(e);
            Element outer = e.getEnclosingElement();
            boolean named = outer instanceof TypeElement && ((TypeElement) outer).getNestingKind() != NestingKind.ANONYMOUS && ((TypeElement) outer).getNestingKind() != NestingKind.LOCAL;
            if (at == null || !named || trees.getSourcePositions().getEndPosition(at.getCompilationUnit(), at.getLeaf()) < 0) return;
            String text = render(at).strip();
            if (text.matches("(?s)(public|private|protected|static|final|synchronized|\\s)*[\\w<>\\[\\], ]+ \\w+\\(\\) \\{\\s*return [\\w.]+;\\s*\\}")) return;
            left.computeIfAbsent(owner(e).replace(BASE, ""), k -> new StringBuilder("// extends " + types.directSupertypes(outer.asType()) + "\n")).append(text).append('\n');
        });
        for (var e : left.entrySet()) {
            // No comments, no log lines, no blank lines, and tabs for the indentation.
            String text = e.getValue().toString().replaceAll("(?s)/\\*.*?\\*/", "").replaceAll("(?m)(^|[\\s;{}])//.*$", "$1")
                .replaceAll("(?s)LOGGER\\.\\w+\\(.*?\\);", "").replaceAll("(?m)^\\s+$|[ \\t]+$", "").replaceAll("\\n{2,}", "\n").replace("\t", " ");
            Files.writeString(to.resolve("src").resolve(e.getKey() + ".java"), text);
        }
        write(to.resolve("wanted.txt"), wanted);
        write(to.resolve("outside.txt"), outside);
        write(to.resolve("library.txt"), library);
        write(to.resolve("features.txt"), features);
        Map<String, long[]> byPackage = new TreeMap<>();
        byClass.forEach((name, list) -> {
            String group = name.contains("plugins.authentic") ? name.replaceAll("^(plugins\\.authentic\\.\\w+).*", "$1") : name.replaceAll("\\.[A-Z].*", "");
            long[] sum = byPackage.computeIfAbsent(group, k -> new long[2]);
            sum[0] += list.stream().mapToLong(Live::lines).sum();
            sum[1] += list.size();
        });
        byPackage.entrySet().stream().sorted((a, b) -> Long.compare(b.getValue()[0], a.getValue()[0]))
            .forEach(e -> System.out.printf("%7d lines %5d methods  %s%n", e.getValue()[0], e.getValue()[1], e.getKey()));
        System.out.printf("scripts use %d engine methods and %d Java methods%n", wanted.size(), outside.size());
    }

    static void write(Path to, Map<String, Integer> counts) throws IOException {
        try (PrintWriter out = new PrintWriter(to.toFile(), "UTF-8")) {
            counts.entrySet().stream().sorted((a, b) -> b.getValue() - a.getValue()).forEach(e -> out.println(e.getValue() + "\t" + e.getKey()));
        }
    }
}
