import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.util.*;
import java.util.stream.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

/** Writes one class of the original as Rust. */
class ClassWriter {
    final TypeElement type;
    final ClassTree tree;
    final TreePath path;
    final String name;
    /** Local variables of the method around a class without a name that its code uses. */
    final List<VariableElement> captured;
    final TypeElement outer;
    final StringBuilder out = new StringBuilder();

    ClassWriter(TypeElement type) {
        this.type = type;
        path = Live.trees.getPath(type) != null ? Live.trees.getPath(type) : Live.paths.get(type);
        tree = (ClassTree) path.getLeaf();
        name = ToRust.name(type);
        captured = captures(type);
        outer = outer(type);
    }

    /** The class whose object this one belongs to, if any. */
    static TypeElement outer(TypeElement c) {
        if (c.getNestingKind() == NestingKind.TOP_LEVEL || c.getKind() != ElementKind.CLASS || c.getModifiers().contains(Modifier.STATIC)) return null;
        Element e = c.getEnclosingElement();
        while (!(e instanceof TypeElement)) {
            if (e.getModifiers().contains(Modifier.STATIC)) return null;
            e = e.getEnclosingElement();
        }
        // Java does not mark a field without a name of its own as static here, so look at the tree.
        for (TreePath p = Live.trees.getPath(c) != null ? Live.trees.getPath(c) : Live.paths.get(c); p != null; p = p.getParentPath()) {
            if (p.getLeaf() instanceof ClassTree && Live.trees.getElement(p) == e) break;
            ModifiersTree m = p.getLeaf() instanceof MethodTree ? ((MethodTree) p.getLeaf()).getModifiers() : p.getLeaf() instanceof VariableTree ? ((VariableTree) p.getLeaf()).getModifiers() : null;
            if (m != null && m.getFlags().contains(Modifier.STATIC)) return null;
        }
        if (e.getKind() != ElementKind.CLASS) return null;
        return (TypeElement) e;
    }

    static final Map<TypeElement, List<VariableElement>> CAPTURES = new HashMap<>();

    static List<VariableElement> captures(TypeElement c) {
        if (c.getNestingKind() != NestingKind.ANONYMOUS && c.getNestingKind() != NestingKind.LOCAL) return List.of();
        return CAPTURES.computeIfAbsent(c, k -> free(Live.trees.getPath(c) != null ? Live.trees.getPath(c) : Live.paths.get(c)));
    }

    /** The local variables that some code uses but does not declare. */
    static List<VariableElement> free(TreePath of) {
        Set<Element> own = new HashSet<>();
        Set<VariableElement> used = new LinkedHashSet<>();
        new Live.Walk() {
            @Override public Void visitVariable(VariableTree tree, Void v) {
                own.add(Live.trees.getElement(getCurrentPath()));
                return super.visitVariable(tree, v);
            }
            @Override public Void visitIdentifier(IdentifierTree tree, Void v) {
                Element e = Live.trees.getElement(getCurrentPath());
                if (e instanceof VariableElement && MethodWriter.local(e) && ((VariableElement) e).getConstantValue() == null) used.add((VariableElement) e);
                return null;
            }
        }.scan(of, null);
        used.removeIf(own::contains);
        return new ArrayList<>(used);
    }

    void line(String s) { out.append(s).append('\n'); }

    static boolean isStatic(Element e) { return e.getModifiers().contains(Modifier.STATIC); }

    /** The parameters in front of the ones that a constructor names: the object around it and what it captured. */
    List<String[]> hidden() {
        List<String[]> all = new ArrayList<>();
        if (outer != null) all.add(new String[] {"outer", ToRust.name(outer)});
        for (VariableElement e : captured) all.add(new String[] {"c_" + ToRust.snake(e.getSimpleName().toString()), ToRust.type(e.asType()), ToRust.copy(e.asType()) ? "" : "&"});
        return all;
    }

    String write() {
        line("");
        List<VariableElement> fields = new ArrayList<>(), statics = new ArrayList<>(), constants = new ArrayList<>(), values = new ArrayList<>();
        for (VariableElement f : ElementFilter.fieldsIn(type.getEnclosedElements())) {
            if (f.getKind() == ElementKind.ENUM_CONSTANT) values.add(f);
            else if (f.getConstantValue() != null && isStatic(f)) constants.add(f);
            else if (!Live.fields.contains(f) || logger(f)) continue;
            else if (isStatic(f)) statics.add(f);
            else fields.add(f);
        }
        List<ExecutableElement> methods = new ArrayList<>();
        for (ExecutableElement m : ElementFilter.methodsIn(type.getEnclosedElements())) if (Live.trees.getTree(m) != null && (Live.live.contains(m) || m.getModifiers().contains(Modifier.ABSTRACT) && ToRust.ids.containsKey(m))) methods.add(m);
        String java = Live.elements.getBinaryName(type).toString();
        List<String> interfaces = type.getInterfaces().stream().map(t -> (TypeElement) ToRust.types().asElement(t)).filter(ToRust::ours).map(ToRust::name).collect(Collectors.toList());
        String struct = fields.stream().map(f -> "        " + ToRust.snake(f.getSimpleName().toString()) + ": " + ToRust.type(f.asType()) + ",\n").collect(Collectors.joining())
            + hidden().stream().map(h -> "        " + h[0] + ": " + h[1] + ",\n").collect(Collectors.joining());
        StringBuilder entries = new StringBuilder();
        for (ExecutableElement m : methods) entries.append(entry(m));
        switch (type.getKind()) {
            case INTERFACE:
                line("interface! { pub " + name + " " + ToRust.quote(java) + " [" + String.join(", ", interfaces) + "] }");
                break;
            case ENUM:
                line("java_enum! {\n    pub " + name + "(" + name + "Fields) " + ToRust.quote(java) + " [" + String.join(", ", interfaces) + "] {\n" + struct + "    }\n    constants {");
                int at = 0;
                for (VariableElement v : values) {
                    TreePath p = new TreePath(path, Live.trees.getTree(v));
                    MethodWriter w = new MethodWriter(this, null);
                    w.thisCode = "it";
                    line("        " + v.getSimpleName() + " = " + at++ + " => |it| " + w.enumConstant(new TreePath(p, ((VariableTree) p.getLeaf()).getInitializer())) + ";");
                }
                line("    }\n}");
                break;
            default: {
                TypeElement up = (TypeElement) ToRust.types().asElement(type.getSuperclass());
                String parent = up == null || !ToRust.ours(up) ? "Obj" : ToRust.name(up);
                if (up != null && !ToRust.ours(up) && !up.getQualifiedName().contentEquals("java.lang.Object")) ToRust.problem("extends " + up);
                line("class! {\n    pub " + name + "(" + name + "Fields): " + parent + ", " + ToRust.quote(java) + " [" + String.join(", ", interfaces) + "]" + " {\n" + struct + "    }\n    methods {\n" + entries + "    }\n}");
            }
        }
        line("");
        line("impl " + name + " {");
        for (VariableElement f : constants) line("    pub const " + f.getSimpleName() + ": " + ToRust.type(f.asType()) + " = " + constant(f) + ";");
        boolean blocks = tree.getMembers().stream().anyMatch(m -> m instanceof BlockTree && ((BlockTree) m).isStatic());
        for (VariableElement f : statics) {
            VariableTree v = (VariableTree) Live.trees.getTree(f);
            String value = v.getInitializer() == null ? "null()" : new MethodWriter(this, null).own(new TreePath(new TreePath(path, v), v.getInitializer()), f.asType());
            line("    #[allow(non_snake_case)]\n    pub fn " + ToRust.fixed(f) + "() -> &'static Field<" + ToRust.type(f.asType()) + "> {" + (blocks ? "\n        Self::class_init();" : "")
                + "\n        static_field!(" + ToRust.type(f.asType()) + " = " + value + ")\n    }");
        }
        if (blocks && !statics.isEmpty()) {
            line("    fn class_init() {\n        once! {");
            for (Tree m : tree.getMembers()) if (m instanceof BlockTree && ((BlockTree) m).isStatic()) out.append(new MethodWriter(this, null).body(new TreePath(path, m), 3));
            line("        }\n    }");
        }
        if (type.getKind() != ElementKind.INTERFACE) for (ExecutableElement m : ElementFilter.constructorsIn(type.getEnclosedElements())) {
            if (Live.live.contains(m) || type.getKind() == ElementKind.ENUM) constructor(m, fields);
        }
        for (ExecutableElement m : methods) method(m);
        line("}");
        return out.toString();
    }

    /** Methods whose code would not make sense in Rust. */
    static final Map<String, String> BY_HAND = Map.of("plugins.Functions.<T>concat", "concat_arrays(array1, array2)",
        "event.rsc.impl.combat.scripts.CombatScriptLoader.loadCombatScripts", "load_combat_scripts(self)",
        "util.rsc.DataConversions.toHex", "to_hex(bytes)", "util.BCrypt.crypt_raw", "crypt_raw(password, salt, log_rounds, cdata)", "net.RSCPacketFilter.ipBanHost", "ip_ban(self, host_address, until)", "net.rsc.PayloadProcessorManager.processed", "process_payload(payload, player)");

    static boolean logger(Element f) {
        return f.asType().toString().endsWith("log4j.Logger");
    }

    String constant(VariableElement f) {
        Object v = f.getConstantValue();
        if (v instanceof String) return "s(" + ToRust.quote((String) v) + ")";
        if (v instanceof Character) return String.valueOf((int) (Character) v);
        if (v instanceof Double || v instanceof Float) return v.toString().contains("E") ? v.toString().replace("E", "e") : v.toString();
        return v.toString();
    }

    static String signature(ExecutableElement m, boolean names) {
        List<String> all = new ArrayList<>();
        boolean waits = ToRust.later.contains(m);
        String ref = waits ? "&'a " : "&";
        for (VariableElement p : m.getParameters()) {
            String t = ToRust.param(p.asType());
            if (t.startsWith("&")) t = ref + t.substring(1);
            all.add((names ? ToRust.snake(p.getSimpleName().toString()) + ": " : "") + t);
        }
        return all.isEmpty() ? "" : ", " + String.join(", ", all);
    }

    static String returns(ExecutableElement m) {
        String t = ToRust.type(m.getReturnType());
        if (ToRust.later.contains(m)) return " -> Later<'a, " + t + ">";
        return t.equals("()") ? "" : " -> " + t;
    }

    static String pointer(ExecutableElement m) {
        boolean waits = ToRust.later.contains(m);
        return ((waits ? "for<'a> fn(&'a Obj" : "fn(&Obj") + signature(m, false) + ")" + returns(m)).replace("'a", "'b");
    }

    String bodyName(ExecutableElement m) {
        return ToRust.dispatched(m) ? ToRust.snake(name) + "_" + ToRust.name(m) : ToRust.name(m);
    }

    /** How others find this method when they only know what it overrides. */
    String entry(ExecutableElement m) {
        if (m.getModifiers().contains(Modifier.ABSTRACT) || isStatic(m) || type.getKind() == ElementKind.INTERFACE) return "";
        String all = "";
        String args = m.getParameters().stream().map(p -> ToRust.snake(p.getSimpleName().toString())).collect(Collectors.joining(", "));
        for (ExecutableElement r : ToRust.roots(m)) {
            if (r == m) continue;
            all += "        " + ToRust.idName(r) + ": " + pointer(r) + " = |this" + (args.isEmpty() ? "" : ", " + args) + "| " + name + "::of(this)." + bodyName(m) + "(" + adapted(r, m, m) + ")" + back(m, r) + ";\n";
        }
        if (m.getSimpleName().contentEquals("compareTo") && m.getParameters().size() == 1)
            all += "        COMPARE_TO: fn(&Obj, &Obj) -> i32 = |this, other| " + name + "::of(this)." + bodyName(m) + "(" + ToRust.type(m.getParameters().get(0).asType()) + "::of(other));\n";
        String of = objectMethod(m);
        if (of != null) all += "        " + of + " = |this" + (args.isEmpty() ? "" : ", " + args) + "| " + name + "::of(this)." + bodyName(m) + "(" + args + ");\n";
        return all;
    }

    /** The arguments of one method for another that it overrides or that overrides it: the types may differ. */
    static String adapted(ExecutableElement given, ExecutableElement wanted, ExecutableElement names) {
        List<String> all = new ArrayList<>();
        for (int i = 0; i < given.getParameters().size(); i++) {
            TypeMirror a = given.getParameters().get(i).asType(), b = wanted.getParameters().get(i).asType();
            String name = ToRust.snake(names.getParameters().get(i).getSimpleName().toString()), x = ToRust.type(a), y = ToRust.type(b);
            all.add(x.equals(y) ? name : ToRust.handle(a) && ToRust.handle(b) ? y + "::of(" + name + ")" : y.equals("Object") ? "&" + name + ".obj()" : (ToRust.copy(b) ? "" : "&") + name + ".cast()");
        }
        return String.join(", ", all);
    }

    static String back(ExecutableElement given, ExecutableElement wanted) {
        String x = ToRust.type(given.getReturnType()), y = ToRust.type(wanted.getReturnType());
        if (x.equals(y)) return "";
        if (ToRust.later.contains(given)) ToRust.problem("another result from a method that waits: " + Live.title(given));
        return y.equals("Object") ? ".obj()" : x.equals("Object") ? ".cast()" : ".up()";
    }

    static String objectMethod(ExecutableElement m) {
        switch (m.toString()) {
            case "equals(java.lang.Object)": return "EQUALS: fn(&Obj, &Object) -> bool";
            case "hashCode()": return "HASH_CODE: fn(&Obj) -> i32";
            case "toString()": return "TO_STRING: fn(&Obj) -> Str";
            default: return null;
        }
    }

    static String generics(ExecutableElement m) {
        List<String> all = new ArrayList<>();
        if (ToRust.later.contains(m)) all.add("'a");
        for (TypeParameterElement t : m.getTypeParameters()) all.add(t + ": Java");
        return all.isEmpty() ? "" : "<" + String.join(", ", all) + ">";
    }

    void method(ExecutableElement m) {
        String n = ToRust.name(m), args = m.getParameters().stream().map(p -> ToRust.snake(p.getSimpleName().toString())).collect(Collectors.joining(", "));
        boolean waits = ToRust.later.contains(m), abs = m.getModifiers().contains(Modifier.ABSTRACT);
        String self = isStatic(m) ? "" : waits ? "&'a self" : "&self";
        String head = "(" + self + (self.isEmpty() ? signature(m, true).replaceFirst("^, ", "") : signature(m, true)) + ")" + returns(m);
        if (ToRust.dispatched(m)) {
            ExecutableElement root = ToRust.roots(m).get(0);
            line("    pub fn " + n + generics(m) + head + " {");
            line("        match self.find::<" + pointer(root) + ">(" + ToRust.idName(root) + ") {");
            line("            Some(found) => found(self.obj_ref()" + (args.isEmpty() ? "" : ", " + adapted(m, root, m)) + ")" + back(root, m) + ",");
            line("            None => " + (abs ? "missing(" + ToRust.quote(Live.title(m)) + ")" : "self." + bodyName(m) + "(" + args + ")") + ",");
            line("        }\n    }");
        }
        if (abs) return;
        TreePath at = Live.trees.getPath(m) != null ? Live.trees.getPath(m) : new TreePath(path, Live.trees.getTree(m));
        MethodWriter w = new MethodWriter(this, m);
        String byHand = BY_HAND.get(Live.title(m).replaceFirst("\\(.*", ""));
        if (byHand != null) { line("    pub fn " + bodyName(m) + generics(m) + head + " {\n        " + byHand + "\n    }"); return; }
        BlockTree body = ((MethodTree) at.getLeaf()).getBody();
        if (body == null) { ToRust.problem("no body: " + Live.title(m)); return; }
        line("    pub fn " + bodyName(m) + generics(m) + head + " {");
        if (waits) line("        Box::pin(async move {");
        out.append(w.body(new TreePath(at, body), waits ? 3 : 2));
        if (waits) line("        })");
        line("    }");
    }

    void constructor(ExecutableElement m, List<VariableElement> fields) {
        MethodTree t = (MethodTree) Live.trees.getTree(m);
        TreePath at = new TreePath(path, t);
        String n = ToRust.name(m), init = n.replaceFirst("new", "init");
        String params = signature(m, true).replaceFirst("^, ", "");
        String args = m.getParameters().stream().map(p -> ToRust.snake(p.getSimpleName().toString())).collect(Collectors.joining(", "));
        String hidden = hidden().stream().map(h -> h[0] + ": " + (h.length > 2 ? h[2] : "&") + h[1]).collect(Collectors.joining(", "));
        if (type.getKind() != ElementKind.ENUM && !type.getModifiers().contains(Modifier.ABSTRACT)) {
            line("    pub fn " + n + "(" + hidden + (hidden.isEmpty() || params.isEmpty() ? "" : ", ") + params + ") -> Self {\n        let this = Self::create();");
            for (String[] h : hidden()) line("        this.f()." + h[0] + ".set(" + h[0] + (h.length > 2 && h[2].isEmpty() ? "" : ".clone()") + ");");
            line("        this." + init + "(" + args + ");\n        this\n    }");
        }
        if (ToRust.later.contains(m)) ToRust.problem("constructor waits: " + Live.title(m));
        MethodWriter w = new MethodWriter(this, m);
        List<? extends StatementTree> body = t.getBody().getStatements();
        BlockTree block = t.getBody();
        int from = 0;
        boolean other = false;
        String first = "";
        w.prepare(new TreePath(at, block));
        if (!body.isEmpty() && body.get(0) instanceof ExpressionStatementTree && ((ExpressionStatementTree) body.get(0)).getExpression() instanceof MethodInvocationTree) {
            MethodInvocationTree call = (MethodInvocationTree) ((ExpressionStatementTree) body.get(0)).getExpression();
            String select = call.getMethodSelect().toString();
            if (select.equals("this") || select.equals("super") || select.endsWith(".super")) {
                from = 1;
                other = select.equals("this");
                TreePath p = new TreePath(new TreePath(new TreePath(at, block), body.get(0)), call);
                first = w.constructorCall(p, other);
            }
        }
        line("    pub fn " + init + "(&self" + (params.isEmpty() ? "" : ", " + params) + ") {");
        w.depth = 2;
        w.copyAssigned(m);
        if (!first.isEmpty()) w.line(first);
        if (!other) for (Tree member : tree.getMembers()) {
            if (member instanceof BlockTree && !((BlockTree) member).isStatic()) {
                TreePath p = new TreePath(path, member);
                for (StatementTree s : ((BlockTree) member).getStatements()) w.statement(new TreePath(p, s));
            }
            if (!(member instanceof VariableTree) || ((VariableTree) member).getInitializer() == null) continue;
            TreePath p = new TreePath(path, member);
            Element f = Live.trees.getElement(p);
            if (fields.contains(f)) w.line("self.f()." + ToRust.snake(f.getSimpleName().toString()) + ".set(" + w.own(new TreePath(p, ((VariableTree) member).getInitializer()), f.asType()) + ");");
        }
        for (int i = from; i < body.size(); i++) w.statement(new TreePath(new TreePath(at, block), body.get(i)));
        out.append(w.out);
        line("    }");
    }
}
