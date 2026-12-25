import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.util.*;
import java.util.function.*;
import java.util.stream.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

/** Writes the code of one method as Rust. */
class MethodWriter {
    /** What an expression gives: a value of its own, a variable that holds one, or a borrowed one. */
    enum Mode { VALUE, PLACE, BORROWED }

    static final int ATOM = 20, UNARY = 14, CAST = 2, BLOCK = 0;

    static class X {
        final String code; final Mode mode; final int prec; boolean literal;
        X(String code, Mode mode, int prec) { this.code = code; this.mode = mode; this.prec = prec; }
        X literal() { literal = true; return this; }
        String at(int need) { return prec < need ? "(" + code + ")" : code; }
    }

    static X value(String code) { return new X(code, Mode.VALUE, ATOM); }

    static class Var {
        String name; Mode mode; boolean deref;
        Var(String name, Mode mode) { this.name = name; this.mode = mode; }
    }

    /** Something that break or continue can aim at. */
    static class Frame {
        Tree tree; String label, onContinue; boolean loop, attempt, usedLabel, broke, continued, returned;
    }

    final ClassWriter in;
    final ExecutableElement method;
    final StringBuilder out = new StringBuilder();
    int depth;
    String thisCode = "self";
    boolean thisOwned;
    /** Set where "this" is not an object of the class being written: a collection that fills itself. */
    TypeMirror selfType;
    TypeMirror returns;
    final Map<Element, Var> vars = new HashMap<>();
    Set<Element> assigned = new HashSet<>();
    final Deque<Frame> frames = new ArrayDeque<>();
    int labels;

    MethodWriter(ClassWriter in, ExecutableElement method) {
        this.in = in;
        this.method = method;
        returns = method == null ? null : method.getReturnType();
        if (method != null) for (VariableElement p : method.getParameters()) {
            vars.put(p, new Var(ToRust.snake(p.getSimpleName().toString()), ToRust.copy(p.asType()) ? Mode.PLACE : Mode.BORROWED));
        }
    }

    static boolean local(Element e) {
        return e.getKind() == ElementKind.LOCAL_VARIABLE || e.getKind() == ElementKind.PARAMETER || e.getKind() == ElementKind.EXCEPTION_PARAMETER || e.getKind() == ElementKind.RESOURCE_VARIABLE;
    }

    void line(String s) {
        out.append("    ".repeat(depth)).append(s).append('\n');
    }

    static Element element(TreePath p) { return Live.trees.getElement(p); }
    static TypeMirror type(TreePath p) { return Live.trees.getTypeMirror(p); }
    static TreePath in(TreePath p, Tree t) { return new TreePath(p, t); }
    static TreePath bare(TreePath p) {
        while (p.getLeaf() instanceof ParenthesizedTree) p = in(p, ((ParenthesizedTree) p.getLeaf()).getExpression());
        return p;
    }

    // ---- bodies

    void prepare(TreePath body) {
        new TreePathScanner<Void, Void>() {
            void hit(Tree t) {
                Element e = element(bare(in(getCurrentPath(), t)));
                if (e != null && local(e)) assigned.add(e);
            }
            @Override public Void visitAssignment(AssignmentTree t, Void v) { hit(t.getVariable()); return super.visitAssignment(t, v); }
            @Override public Void visitCompoundAssignment(CompoundAssignmentTree t, Void v) { hit(t.getVariable()); return super.visitCompoundAssignment(t, v); }
            @Override public Void visitUnary(UnaryTree t, Void v) {
                if (t.getKind().name().contains("CREMENT")) hit(t.getExpression());
                return super.visitUnary(t, v);
            }
        }.scan(body, null);
    }

    void copyAssigned(ExecutableElement m) {
        for (VariableElement p : m.getParameters()) if (assigned.contains(p)) {
            Var v = vars.get(p);
            line("let mut " + v.name + " = " + v.name + (v.mode == Mode.PLACE ? "" : ".clone()") + ";");
            v.mode = Mode.PLACE;
        }
    }

    String body(TreePath block, int depth) {
        this.depth = depth;
        prepare(block);
        if (method != null) copyAssigned(method);
        List<? extends StatementTree> all = ((BlockTree) block.getLeaf()).getStatements();
        statements(block, all);
        if (returns != null && returns.getKind() != TypeKind.VOID && !all.isEmpty() && !(all.get(all.size() - 1) instanceof ReturnTree)) line("unreachable!()");
        return out.toString();
    }

    void statements(TreePath parent, List<? extends StatementTree> all) {
        for (StatementTree s : all) {
            statement(in(parent, s));
            if (Live.leaves(in(parent, s))) break;
        }
    }

    /** A statement as the body of something: without its own braces. */
    void inner(TreePath p) {
        depth++;
        if (p.getLeaf() instanceof BlockTree) statements(p, ((BlockTree) p.getLeaf()).getStatements());
        else statement(p);
        depth--;
    }

    Var declare(Element e, Mode mode) {
        String name = ToRust.snake(e.getSimpleName().toString());
        while (true) {
            String n = name;
            if (vars.entrySet().stream().noneMatch(v -> v.getValue().name.equals(n) && !v.getKey().getSimpleName().equals(e.getSimpleName()))) break;
            name += "_";
        }
        Var v = new Var(name, mode);
        vars.put(e, v);
        return v;
    }

    void statement(TreePath p) {
        Tree tree = p.getLeaf();
        if (tree instanceof BlockTree) {
            line("{");
            inner(p);
            line("}");
        } else if (tree instanceof ExpressionStatementTree) {
            effect(in(p, ((ExpressionStatementTree) tree).getExpression()));
        } else if (tree instanceof VariableTree) {
            VariableTree t = (VariableTree) tree;
            Element e = element(p);
            boolean change = assigned.contains(e);
            String start = t.getInitializer() == null ? blank(e.asType()) : own(in(p, t.getInitializer()), e.asType());
            if (hoisted.contains(e)) {
                if (t.getInitializer() != null) line(vars.get(e).name + " = " + start + ";");
                return;
            }
            Var v = declare(e, Mode.PLACE);
            line("let " + (change ? "mut " : "") + v.name + ": " + ToRust.type(e.asType()) + " = " + start + ";");
        } else if (tree instanceof IfTree) {
            If((IfTree) tree, p, "");
        } else if (tree instanceof ReturnTree) {
            ExpressionTree e = ((ReturnTree) tree).getExpression();
            giveBack(e == null ? "" : own(in(p, e), returns));
        } else if (tree instanceof WhileLoopTree) {
            WhileLoopTree t = (WhileLoopTree) tree;
            Object always = Live.constant(in(p, t.getCondition()));
            loop(tree, label(p), always == Boolean.TRUE ? "loop" : "while " + own(in(p, t.getCondition()), null), in(p, t.getStatement()), null);
        } else if (tree instanceof DoWhileLoopTree) {
            DoWhileLoopTree t = (DoWhileLoopTree) tree;
            loop(tree, label(p), "loop", in(p, t.getStatement()), () -> line("if !(" + own(in(p, t.getCondition()), null) + ") { break; }"));
        } else if (tree instanceof ForLoopTree) {
            For((ForLoopTree) tree, p);
        } else if (tree instanceof EnhancedForLoopTree) {
            EnhancedForLoopTree t = (EnhancedForLoopTree) tree;
            TreePath of = in(p, t.getExpression());
            TypeMirror from = type(of), item;
            if (from.getKind() == TypeKind.ARRAY) item = ((ArrayType) from).getComponentType();
            else item = argument(from, "java.lang.Iterable", 0);
            Element e = element(in(p, t.getVariable()));
            String all = expr(of).at(ATOM);
            Var v = declare(e, Mode.PLACE);
            X x = item == null ? null : convert(new X(v.name, Mode.PLACE, ATOM), item, e.asType());
            boolean change = assigned.contains(e);
            String l = label(p);
            loop(tree, l, "for " + (change ? "mut " : "") + v.name + " in " + all + ".each()", in(p, t.getStatement()), null,
                x == null || x.code.equals(v.name) ? null : "let " + v.name + ": " + ToRust.type(e.asType()) + " = " + x.code + ";");
        } else if (tree instanceof LabeledStatementTree) {
            statement(in(p, ((LabeledStatementTree) tree).getStatement()));
        } else if (tree instanceof BreakTree || tree instanceof ContinueTree) {
            jump(tree instanceof BreakTree, tree instanceof BreakTree ? ((BreakTree) tree).getLabel() : ((ContinueTree) tree).getLabel());
        } else if (tree instanceof SwitchTree) {
            Switch((SwitchTree) tree, p);
        } else if (tree instanceof SynchronizedTree) {
            line("{");
            inner(in(p, ((SynchronizedTree) tree).getBlock()));
            line("}");
        } else if (tree instanceof ThrowTree) {
            line("throw(" + own(in(p, ((ThrowTree) tree).getExpression()), null) + ");");
        } else if (tree instanceof TryTree) {
            Try((TryTree) tree, p);
        } else if (!(tree instanceof EmptyStatementTree || tree instanceof AssertTree || tree instanceof ClassTree)) {
            ToRust.problem("statement " + tree.getKind());
        }
    }

    final Set<Element> hoisted = new HashSet<>();

    static String blank(TypeMirror t) {
        if (!t.getKind().isPrimitive()) return "null()";
        return t.getKind() == TypeKind.BOOLEAN ? "false" : t.getKind() == TypeKind.DOUBLE || t.getKind() == TypeKind.FLOAT ? "0.0" : "0";
    }

    static String label(TreePath p) {
        Tree up = p.getParentPath() == null ? null : p.getParentPath().getLeaf();
        return up instanceof LabeledStatementTree ? "'" + ToRust.snake(((LabeledStatementTree) up).getLabel().toString()) : null;
    }

    void giveBack(String value) {
        Frame f = frames.stream().filter(x -> x.attempt).findFirst().orElse(null);
        if (f == null) line("return" + (value.isEmpty() ? "" : " " + value) + ";");
        else { f.returned = true; line("return Flow::Return(" + (value.isEmpty() ? "()" : value) + ");"); }
    }

    void jump(boolean leave, javax.lang.model.element.Name label) {
        String l = label == null ? null : "'" + ToRust.snake(label.toString());
        boolean crossed = false;
        for (Frame f : frames) {
            if (f.attempt) {
                if (leave) f.broke = true; else f.continued = true;
                if (label != null) ToRust.problem("a jump to a label out of try");
                line("return Flow::" + (leave ? "Break" : "Continue") + ";");
                return;
            }
            if (l != null ? l.equals(f.label) && f.loop : f.loop || leave) {
                if (!f.loop) { f.usedLabel = true; line("break " + f.label + ";"); return; }
                if (!leave && f.onContinue != null) { f.usedLabel = true; line("break " + f.onContinue + ";"); return; }
                line((leave ? "break" : "continue") + (l == null ? "" : " " + l) + ";");
                return;
            }
        }
        ToRust.problem("a jump to nowhere");
    }

    void loop(Tree tree, String label, String head, TreePath body, Runnable after) { loop(tree, label, head, body, after, null); }

    void loop(Tree tree, String label, String head, TreePath body, Runnable after, String first) {
        Frame f = new Frame();
        f.tree = tree; f.loop = true; f.label = label;
        if (after != null) f.onContinue = "'step" + ++labels;
        line((label == null ? "" : label + ": ") + head + " {");
        if (first != null) { depth++; line(first); depth--; }
        frames.push(f);
        int start = out.length();
        inner(body);
        frames.pop();
        if (after != null) {
            if (f.usedLabel) {
                String written = out.substring(start);
                out.setLength(start);
                line("    " + f.onContinue + ": {");
                for (String s : written.split("\n")) out.append("    ").append(s).append('\n');
                line("    }");
            }
            depth++;
            after.run();
            depth--;
        }
        line("}");
    }

    boolean fixed(TreePath p) {
        p = bare(p);
        if (Live.constant(p) != null) return true;
        Element e = element(p);
        return e != null && local(e) && !assigned.contains(e) && p.getLeaf() instanceof IdentifierTree;
    }

    void For(ForLoopTree t, TreePath p) {
        // "for (int i = a; i < b; i++)", where nothing else changes i or b, is a range.
        if (t.getInitializer().size() == 1 && t.getInitializer().get(0) instanceof VariableTree && t.getUpdate().size() == 1 && t.getCondition() instanceof BinaryTree) {
            VariableTree v = (VariableTree) t.getInitializer().get(0);
            BinaryTree c = (BinaryTree) t.getCondition();
            TreePath vp = in(p, v), cp = in(p, c);
            Element e = element(vp);
            boolean below = c.getKind() == Tree.Kind.LESS_THAN, to = c.getKind() == Tree.Kind.LESS_THAN_EQUAL;
            boolean up = t.getUpdate().get(0).getExpression().toString().matches("(\\+\\+" + v.getName() + "|" + v.getName() + "\\+\\+)");
            int[] changes = {0};
            new TreePathScanner<Void, Void>() {
                void hit(Tree x) { if (element(bare(in(getCurrentPath(), x))) == e) changes[0]++; }
                @Override public Void visitAssignment(AssignmentTree x, Void w) { hit(x.getVariable()); return super.visitAssignment(x, w); }
                @Override public Void visitCompoundAssignment(CompoundAssignmentTree x, Void w) { hit(x.getVariable()); return super.visitCompoundAssignment(x, w); }
                @Override public Void visitUnary(UnaryTree x, Void w) { if (x.getKind().name().contains("CREMENT")) hit(x.getExpression()); return super.visitUnary(x, w); }
            }.scan(in(p, t.getStatement()), null);
            if ((below || to) && up && changes[0] == 0 && e.asType().getKind() == TypeKind.INT && type(in(cp, c.getRightOperand())).getKind() == TypeKind.INT
                && element(in(cp, c.getLeftOperand())) == e && fixed(in(cp, c.getRightOperand())) && v.getInitializer() != null) {
                String from = expr(in(vp, v.getInitializer())).at(3);
                Var var = declare(e, Mode.PLACE);
                loop(t, label(p), "for " + var.name + " in " + from + (to ? "..=" : "..") + expr(in(cp, c.getRightOperand())).at(3), in(p, t.getStatement()), null);
                return;
            }
        }
        String label = label(p);
        boolean scope = !t.getInitializer().isEmpty();
        if (scope) { line("{"); depth++; }
        for (StatementTree s : t.getInitializer()) statement(in(p, s));
        String head = t.getCondition() == null || Live.constant(in(p, t.getCondition())) == Boolean.TRUE ? "loop" : "while " + own(in(p, t.getCondition()), null);
        loop(t, label, head, in(p, t.getStatement()), () -> { for (ExpressionStatementTree s : t.getUpdate()) statement(in(p, s)); });
        if (scope) { depth--; line("}"); }
    }

    void If(IfTree t, TreePath p, String before) {
        Object c = Live.constant(in(p, t.getCondition()));
        if (c != null) {
            StatementTree kept = (Boolean) c ? t.getThenStatement() : t.getElseStatement();
            if (before.isEmpty()) {
                if (kept != null) {
                    if (kept instanceof BlockTree && ((BlockTree) kept).getStatements().stream().noneMatch(s -> s instanceof VariableTree)) statements(in(p, kept), ((BlockTree) kept).getStatements());
                    else statement(in(p, kept));
                }
            } else {
                line(before + "{");
                if (kept != null) inner(in(p, kept));
                line("}");
            }
            return;
        }
        line(before + "if " + own(in(p, t.getCondition()), null) + " {");
        inner(in(p, t.getThenStatement()));
        if (t.getElseStatement() == null) line("}");
        else if (t.getElseStatement() instanceof IfTree) If((IfTree) t.getElseStatement(), in(p, t.getElseStatement()), "} else ");
        else {
            line("} else {");
            inner(in(p, t.getElseStatement()));
            line("}");
        }
    }

    void Switch(SwitchTree t, TreePath p) {
        TreePath on = in(p, t.getExpression());
        TypeMirror kind = type(on);
        X x = expr(on);
        String what = ToRust.isString(kind) ? x.at(ATOM) + ".str()" : ToRust.boxed(kind) ? x.at(ATOM) + ".unwrap()" : ToRust.isEnum(kind) ? x.at(ATOM) + ".checked()" : x.at(3);
        // A variable that one case declares belongs to the others too.
        Set<Element> declared = new LinkedHashSet<>(), shared = new LinkedHashSet<>();
        for (CaseTree c : t.getCases()) if (c.getStatements() != null) {
            new TreePathScanner<Void, Void>() {
                @Override public Void visitIdentifier(IdentifierTree i, Void v) { if (declared.contains(element(getCurrentPath()))) shared.add(element(getCurrentPath())); return null; }
            }.scan(in(p, c), null);
            for (StatementTree s : c.getStatements()) if (s instanceof VariableTree) declared.add(element(in(in(p, c), s)));
        }
        for (Element e : shared) {
            hoisted.add(e);
            assigned.add(e);
            Var v = declare(e, Mode.PLACE);
            line("let mut " + v.name + ": " + ToRust.type(e.asType()) + " = " + blank(e.asType()) + ";");
        }
        Frame f = new Frame();
        f.tree = t; f.label = "'cases" + ++labels;
        frames.push(f);
        int start = out.length();
        line("match " + what + " {");
        List<? extends CaseTree> cases = t.getCases();
        List<String> patterns = new ArrayList<>();
        boolean isDefault = false, hadDefault = false;
        StringBuilder last = new StringBuilder();
        for (int i = 0; i < cases.size(); i++) {
            CaseTree c = cases.get(i);
            TreePath cp = in(p, c);
            if (c.getExpressions().isEmpty()) isDefault = true;
            for (ExpressionTree e : c.getExpressions()) patterns.add(pattern(in(cp, e), kind));
            if (c.getStatements() != null && c.getStatements().isEmpty() && i + 1 < cases.size()) continue;
            int from = out.length();
            line("    " + (isDefault ? "_" : String.join(" | ", patterns)) + " => {");
            depth += 2;
            for (int j = i; j < cases.size(); j++) {
                TreePath jp = in(p, cases.get(j));
                boolean left = false;
                List<? extends StatementTree> all = cases.get(j).getStatements();
                if (all.size() == 1 && all.get(0) instanceof BlockTree) { jp = in(jp, all.get(0)); all = ((BlockTree) all.get(0)).getStatements(); }
                for (StatementTree s : all) {
                    if (s instanceof BreakTree && ((BreakTree) s).getLabel() == null) { left = true; break; }
                    statement(in(jp, s));
                    if (Live.leaves(in(jp, s))) { left = true; break; }
                }
                if (left) break;
            }
            depth -= 2;
            line("    }");
            if (isDefault) { last.append(out.substring(from)); out.setLength(from); hadDefault = true; }
            patterns.clear();
            isDefault = false;
        }
        out.append(last);
        if (!hadDefault) line("    _ => {}");
        line("}");
        frames.pop();
        if (f.usedLabel) {
            String written = out.substring(start);
            out.setLength(start);
            line(f.label + ": {");
            for (String s : written.split("\n")) out.append("    ").append(s).append('\n');
            line("}");
        }
    }

    String pattern(TreePath p, TypeMirror kind) {
        p = bare(p);
        if (ToRust.isEnum(kind)) return ToRust.type(kind) + "::" + p.getLeaf().toString().replaceAll(".*\\.", "");
        if (p.getLeaf() instanceof LiteralTree) {
            Object v = ((LiteralTree) p.getLeaf()).getValue();
            return v instanceof String ? ToRust.quote((String) v) : v instanceof Character ? (int) (Character) v + "" : v.toString();
        }
        Object v = Live.constant(p);
        Element e = element(p);
        if (e instanceof VariableElement && e.getKind().isField() && ((VariableElement) e).getConstantValue() != null && !ToRust.isString(e.asType())) return constantPath(e);
        if (e instanceof VariableElement && ((VariableElement) e).getConstantValue() instanceof String) return ToRust.quote((String) ((VariableElement) e).getConstantValue());
        if (v == null) ToRust.problem("a case that is no constant: " + p.getLeaf());
        return String.valueOf(v);
    }

    void Try(TryTree t, TreePath p) {
        if (!t.getResources().isEmpty()) ToRust.problem("try with resources");
        boolean last = t.getFinallyBlock() != null, both = last && !t.getCatches().isEmpty();
        if (both) { attempt(() -> catches(t, p), waits(p), t.getFinallyBlock() == null ? null : in(p, t.getFinallyBlock()), null); return; }
        if (last) attempt(() -> inner(in(p, t.getBlock())), waits(p), in(p, t.getFinallyBlock()), null);
        else catches(t, p);
    }

    void catches(TryTree t, TreePath p) {
        attempt(() -> inner(in(p, t.getBlock())), waits(in(p, t.getBlock())), null, () -> {
            line("Err(thrown) => {");
            depth++;
            String before = "";
            boolean all = false;
            for (CatchTree c : t.getCatches()) {
                TreePath cp = in(p, c), vp = in(cp, c.getParameter());
                List<String> kinds = new ArrayList<>();
                Tree kind = c.getParameter().getType();
                if (kind instanceof UnionTypeTree) for (Tree k : ((UnionTypeTree) kind).getTypeAlternatives()) kinds.add(simple(type(in(in(vp, kind), k))));
                else kinds.add(simple(type(in(vp, kind))));
                all = kinds.stream().anyMatch(k -> k.equals("Exception") || k.equals("Throwable"));
                String name = declare(element(vp), Mode.PLACE).name;
                line(before + (all ? "{" : "if " + kinds.stream().map(k -> "thrown.is_a(" + ToRust.quote(k) + ")").collect(Collectors.joining(" || ")) + " {"));
                depth++;
                line("let " + name + " = thrown;");
                depth--;
                inner(in(cp, c.getBlock()));
                before = "} else ";
                if (all) break;
            }
            line(all ? "}" : "} else { throw(thrown) }");
            depth--;
            line("}");
        });
    }

    static String simple(TypeMirror t) {
        return ToRust.types().asElement(t).getSimpleName().toString();
    }

    void attempt(Runnable body, boolean waits, TreePath last, Runnable error) {
        Frame f = new Frame();
        f.attempt = true;
        frames.push(f);
        TypeMirror r = returns;
        String result = "result" + ++labels;
        line("let " + result + ": Result<Flow<" + (r == null ? "()" : ToRust.type(r)) + ">, Throwable> = " + (waits ? "attempt_later(async {" : "attempt(|| {"));
        body.run();
        line("    Flow::Next");
        line(waits ? "}).await;" : "});");
        frames.pop();
        if (last != null) statements(last, ((BlockTree) last.getLeaf()).getStatements());
        line("match " + result + " {");
        depth++;
        line("Ok(Flow::Next) => {}");
        if (f.returned) { line("Ok(Flow::Return(value)) => {"); depth++; giveBack(r != null && r.getKind() == TypeKind.VOID ? "" : "value"); depth--; line("}"); }
        if (f.broke) { line("Ok(Flow::Break) => {"); depth++; jump(true, null); depth--; line("}"); }
        if (f.continued) { line("Ok(Flow::Continue) => {"); depth++; jump(false, null); depth--; line("}"); }
        if (!f.returned || !f.broke || !f.continued) line("Ok(_) => unreachable!(),");
        if (error != null) error.run(); else line("Err(thrown) => throw(thrown),");
        depth--;
        line("}");
    }

    boolean waits(TreePath p) {
        if (!waiting()) return false;
        boolean[] found = {false};
        new Live.Walk() {
            @Override public Void visitMethodInvocation(MethodInvocationTree t, Void v) {
                if (ToRust.later.contains(element(getCurrentPath()))) found[0] = true;
                return super.visitMethodInvocation(t, v);
            }
            @Override public Void visitLambdaExpression(LambdaExpressionTree t, Void v) { return null; }
            @Override public Void visitClass(ClassTree t, Void v) { return null; }
        }.scan(p, null);
        return found[0];
    }

    // ---- expressions used for what they do

    static boolean skipped(TreePath p) {
        if (!(p.getLeaf() instanceof MethodInvocationTree)) return false;
        // Only what is called: a whole script or class can be among the arguments, and may write a log somewhere.
        String text = ((MethodInvocationTree) p.getLeaf()).getMethodSelect().toString();
        Element e = element(p);
        String owner = Live.owner(e);
        return owner.startsWith("org.apache.logging") || owner.equals("java.io.PrintStream") || text.endsWith("getGameLogger().addQuery") || text.endsWith("submitSqlLogging")
            || text.endsWith(".printStackTrace") || owner.startsWith(ToRust.BASE + "plugins.custom.") && ToRust.type(((ExecutableElement) e).getReturnType()).equals("()")
            || owner.endsWith(".PcapLogger") || owner.endsWith(".DiscordService");
    }

    void effect(TreePath p) {
        p = bare(p);
        Tree t = p.getLeaf();
        if (skipped(p)) return;
        if (t instanceof AssignmentTree) {
            AssignmentTree a = (AssignmentTree) t;
            TreePath to = bare(in(p, a.getVariable()));
            // a = b = c
            line(store(to, own(in(p, a.getExpression()), type(to))) + ";");
        } else if (t instanceof CompoundAssignmentTree) {
            line(compound(p) + ";");
        } else if (t instanceof UnaryTree && t.getKind().name().contains("CREMENT")) {
            line(step(p) + ";");
        } else {
            line(expr(p).code + ";");
        }
    }

    boolean simple(TreePath p) {
        p = bare(p);
        Tree t = p.getLeaf();
        if (t instanceof LiteralTree) return true;
        if (t instanceof IdentifierTree) return true;
        if (t instanceof MemberSelectTree) return element(p) != null && (element(p).getKind().isClass() || element(p).getKind() == ElementKind.PACKAGE || simple(in(p, ((MemberSelectTree) t).getExpression())));
        if (t instanceof BinaryTree) return simple(in(p, ((BinaryTree) t).getLeftOperand())) && simple(in(p, ((BinaryTree) t).getRightOperand()));
        if (t instanceof ArrayAccessTree) return simple(in(p, ((ArrayAccessTree) t).getExpression())) && simple(in(p, ((ArrayAccessTree) t).getIndex()));
        return false;
    }

    /** Puts a value into a variable, field or array. */
    String store(TreePath to, String value) {
        if (to.getLeaf() instanceof ArrayAccessTree) {
            ArrayAccessTree a = (ArrayAccessTree) to.getLeaf();
            return expr(in(to, a.getExpression())).at(ATOM) + ".set(" + own(in(to, a.getIndex()), Live.types.getPrimitiveType(TypeKind.INT)) + ", " + value + ")";
        }
        Element e = element(to);
        if (local(e) && vars.containsKey(e)) return vars.get(e).name + " = " + value;
        return field(to) + ".set(" + value + ")";
    }

    String compound(TreePath p) {
        CompoundAssignmentTree t = (CompoundAssignmentTree) p.getLeaf();
        TreePath to = bare(in(p, t.getVariable())), by = in(p, t.getExpression());
        return change(to, t.getKind(), by);
    }

    static final Map<String, String> OPS = Map.of("PLUS", "+", "MINUS", "-", "MULTIPLY", "*", "DIVIDE", "/", "REMAINDER", "%", "AND", "&", "OR", "|", "XOR", "^", "LEFT_SHIFT", "<<", "RIGHT_SHIFT", ">>");

    String change(TreePath to, Tree.Kind kind, TreePath by) {
        TypeMirror type = type(to);
        String op = kind.name().replace("_ASSIGNMENT", "");
        if (ToRust.isString(type)) {
            return store(to, "cat!(" + expr(to).code + ", " + operand(by) + ")");
        }
        TypeMirror raw = unboxed(type), other = unboxed(type(by));
        boolean shift = op.endsWith("SHIFT");
        TypeMirror wide = raw.getKind() == TypeKind.BOOLEAN ? raw : shift ? ToRust.unaryPromote(raw) : ToRust.promote(raw, other);
        String sign = OPS.get(op);
        if (sign == null) { ToRust.problem("compound " + op); sign = "+"; }
        String amount = shift ? expr(by).at(UNARY) : own(by, wide);
        if (type.getKind() == wide.getKind()) {
            Element e = to.getLeaf() instanceof ArrayAccessTree ? null : element(to);
            if (e != null && local(e) && vars.containsKey(e)) return vars.get(e).name + " " + sign + "= " + amount;
            if (e != null && op.equals("PLUS")) return field(to) + ".add(" + amount + ")";
            if (e != null && op.equals("MINUS")) return field(to) + ".sub(" + amount + ")";
            if (e == null && (op.equals("PLUS") || op.equals("MINUS"))) {
                ArrayAccessTree a = (ArrayAccessTree) to.getLeaf();
                return expr(in(to, a.getExpression())).at(ATOM) + (op.equals("PLUS") ? ".add(" : ".sub(") + own(in(to, a.getIndex()), Live.types.getPrimitiveType(TypeKind.INT)) + ", " + amount + ")";
            }
        }
        if (!simple(to) && !to.getLeaf().toString().startsWith("getTile(")) ToRust.problem("a change to something that is worked out twice: " + to.getLeaf());
        X now = convert(expr(to), type, wide);
        X result = new X(now.at(12) + " " + sign + " (" + amount + ")", Mode.VALUE, 11);
        X back = convert(convert(result, wide, raw), raw, type);
        return store(to, back.code);
    }

    String step(TreePath p) {
        UnaryTree t = (UnaryTree) p.getLeaf();
        TreePath to = bare(in(p, t.getExpression()));
        boolean up = t.getKind().name().endsWith("INCREMENT");
        TypeMirror type = type(to);
        Element e = to.getLeaf() instanceof ArrayAccessTree ? null : element(to);
        if (ToRust.boxed(type)) {
            return store(to, "Some(" + expr(to).at(ATOM) + ".unwrap() " + (up ? "+" : "-") + " 1)");
        }
        String one = type.getKind() == TypeKind.DOUBLE ? "1.0" : "1";
        if (e != null && local(e) && vars.containsKey(e)) return vars.get(e).name + (up ? " += " : " -= ") + one;
        if (e == null) {
            ArrayAccessTree a = (ArrayAccessTree) to.getLeaf();
            return expr(in(to, a.getExpression())).at(ATOM) + (up ? ".add(" : ".sub(") + own(in(to, a.getIndex()), Live.types.getPrimitiveType(TypeKind.INT)) + ", " + one + ")";
        }
        return field(to) + (up ? ".add(" : ".sub(") + one + ")";
    }

    // ---- conversions

    static TypeMirror unboxed(TypeMirror t) {
        if (t.getKind().isPrimitive()) return t;
        try { return Live.types.unboxedType(t); } catch (IllegalArgumentException e) { return t; }
    }

    /** The value itself, as the type asked for. */
    String own(TreePath p, TypeMirror to) { return owned(p, to).code; }

    X owned(TreePath p, TypeMirror to) {
        p = bare(p);
        if (p.getLeaf() instanceof LambdaExpressionTree || p.getLeaf() instanceof MemberReferenceTree) return value(lambda(p, to, true));
        TypeMirror from = type(p);
        X x = convert(expr(p), from, to == null ? unboxed(from) : to);
        if (x.mode == Mode.VALUE || copyType(p, to == null ? from : to)) return x;
        return value(x.at(ATOM) + ".clone()");
    }

    static boolean copyType(TreePath p, TypeMirror t) { return ToRust.copy(t); }

    /** Borrowed, for a parameter that wants it so. */
    String borrowed(TreePath p, TypeMirror to) {
        p = bare(p);
        if (p.getLeaf() instanceof LambdaExpressionTree || p.getLeaf() instanceof MemberReferenceTree) return "&" + lambda(p, to, true);
        X x = convertBorrowed(expr(p), type(p), to);
        return x.mode == Mode.BORROWED ? x.code : "&" + x.at(UNARY);
    }

    X convertBorrowed(X x, TypeMirror from, TypeMirror to) {
        // Rust itself goes from a class to the one above it here.
        if (ToRust.handle(from) && ToRust.handle(to) && above(from, to)) return x;
        return convert(x, from, to);
    }

    static boolean above(TypeMirror from, TypeMirror to) {
        for (TypeMirror t = from; t.getKind() == TypeKind.DECLARED; t = ((TypeElement) ((DeclaredType) t).asElement()).getSuperclass()) {
            if (ToRust.types().isSameType(ToRust.types().erasure(t), ToRust.types().erasure(to))) return true;
            if (((DeclaredType) t).asElement().getKind() == ElementKind.INTERFACE) return false;
        }
        return false;
    }

    X convert(X x, TypeMirror from, TypeMirror to) {
        if (to == null || to.getKind() == TypeKind.VOID || to.getKind() == TypeKind.NONE || from.getKind() == TypeKind.VOID) return x;
        if (from.getKind() == TypeKind.NULL) return value("null()");
        boolean fp = from.getKind().isPrimitive(), tp = to.getKind().isPrimitive();
        if (fp && tp) return number(x, from.getKind(), to.getKind());
        if (fp) {
            if (ToRust.boxed(to)) return value("Some(" + number(x, from.getKind(), unboxed(to).getKind()).code + ")");
            return value(x.literal || x.prec < ATOM ? "Object::from(" + typed(x, from) + ")" : x.code + ".obj()");
        }
        if (tp) {
            if (ToRust.boxed(from)) return number(value(x.at(ATOM) + ".unwrap()"), unboxed(from).getKind(), to.getKind());
            return value(x.at(ATOM) + ".cast::<Option<" + ToRust.type(to) + ">>().unwrap()");
        }
        String a = ToRust.type(from), b = ToRust.type(to);
        if (a.equals(b) || to.getKind() == TypeKind.TYPEVAR && from.getKind() != TypeKind.DECLARED) return x;
        if (b.equals("Object")) return value(x.at(ATOM) + ".obj()");
        if (ToRust.handle(from) && ToRust.handle(to)) return value(x.at(ATOM) + ".up()");
        if (a.startsWith("Set<") && b.startsWith("List<")) return value(x.at(ATOM) + ".list()");
        if (a.equals("List<GameTickEvent>") && b.startsWith("List<Callable<")) return x;
        if (a.startsWith("List<") && b.startsWith("List<")) {
            List<? extends TypeMirror> of = ((DeclaredType) to).getTypeArguments();
            if (of.isEmpty() || of.get(0).getKind() == TypeKind.WILDCARD && ((WildcardType) of.get(0)).getExtendsBound() == null) return x;
            ToRust.problem("a list of another type: " + a + " to " + b);
            return value(x.at(ATOM) + ".list_of()");
        }
        if (a.startsWith("Multimap<") && b.startsWith("Multimap<")) return value(x.at(ATOM) + ".multimap_of()");
        if (a.startsWith("Comparator<") && b.startsWith("Comparator<")) return value(x.at(ATOM) + ".for_others()");
        if (b.startsWith("Comparator<") && ToRust.handle(from)) return value("{ let it = " + x.code + "; " + b.replaceFirst("<", "::<") + "::new(move |a, b| it.compare(a, b)) }");
        if (a.startsWith("Array<") && b.startsWith("Array<")) return value(x.at(ATOM) + ".array_of()");
        if (to.getKind() == TypeKind.TYPEVAR || a.equals("Object")) return value(x.at(ATOM) + ".cast()");
        ToRust.problem("conversion of " + a + " to " + b);
        return x;
    }

    static String typed(X x, TypeMirror t) {
        return x.literal && !x.code.contains("'") && t.getKind() != TypeKind.BOOLEAN && !x.code.matches(".*[iuf]\\d+$") ? x.code + "_" + ToRust.type(t) : x.code;
    }

    static X number(X x, TypeKind from, TypeKind to) {
        if (from == to || from == TypeKind.BOOLEAN || to == TypeKind.BOOLEAN) return x;
        String t = ToRust.type(Live.types.getPrimitiveType(to));
        if (x.literal && x.code.matches("-?\\d+")) {
            boolean real = to == TypeKind.DOUBLE || to == TypeKind.FLOAT;
            // A number that does not fit is cut off, as in Java.
            long n = Long.parseLong(x.code), cut = to == TypeKind.BYTE ? (byte) n : to == TypeKind.SHORT ? (short) n : to == TypeKind.CHAR ? (char) n : to == TypeKind.INT ? (int) n : n;
            if (cut != n) return new X(cut < 0 ? "(" + cut + "_" + t + ")" : cut + "_" + t, Mode.VALUE, ATOM);
            return new X(x.code + (real ? ".0" : ""), Mode.VALUE, x.prec).literal();
        }
        boolean fromReal = from == TypeKind.DOUBLE || from == TypeKind.FLOAT;
        String first = fromReal && (to == TypeKind.BYTE || to == TypeKind.SHORT || to == TypeKind.CHAR) ? " as i32" : "";
        return new X(x.at(UNARY) + first + " as " + t, Mode.VALUE, CAST);
    }

    // ---- expressions

    X self() {
        return new X(thisCode, thisOwned ? Mode.PLACE : Mode.BORROWED, ATOM);
    }

    /** The object that a member without anything in front belongs to. */
    String owner(Element member) {
        if (selfType != null && ToRust.types().isSubtype(ToRust.types().erasure(selfType), ToRust.types().erasure(ToRust.above(member).asType()))) return thisCode;
        TypeElement at = in.type, of = ToRust.above(member);
        String code = thisCode;
        while (at != null && !ToRust.types().isSubtype(ToRust.types().erasure(at.asType()), ToRust.types().erasure(of.asType()))) {
            code += ".f().outer.get()";
            at = ClassWriter.outer(at);
        }
        if (at == null) ToRust.problem("no outer object for " + Live.title(member) + " in " + in.type);
        return code;
    }

    TypeElement ownerType(Element member) {
        TypeElement at = in.type, of = ToRust.above(member);
        while (at != null && !ToRust.types().isSubtype(ToRust.types().erasure(at.asType()), ToRust.types().erasure(of.asType()))) at = ClassWriter.outer(at);
        return at == null ? in.type : at;
    }

    static String constantPath(Element e) {
        TypeElement c = ToRust.above(e);
        return ToRust.name(c) + "::" + e.getSimpleName();
    }

    /** The place of a field, without reading it. */
    String field(TreePath p) {
        Element e = element(p);
        if (local(e)) return thisCode + ".f().c_" + ToRust.snake(e.getSimpleName().toString());
        TypeElement c = ToRust.above(e);
        String name = ToRust.snake(e.getSimpleName().toString());
        if (e.getModifiers().contains(Modifier.STATIC)) return ToRust.name(c) + "::" + ToRust.fixed((VariableElement) e) + "()";
        if (p.getLeaf() instanceof MemberSelectTree) {
            TreePath of = bare(in(p, ((MemberSelectTree) p.getLeaf()).getExpression()));
            String text = of.getLeaf().toString();
            X x = text.equals("super") ? self() : expr(of);
            TypeMirror t = text.equals("super") ? in.type.getSuperclass() : type(of);
            boolean same = !text.equals("super") && ToRust.types().asElement(t) == c;
            return (same ? x.at(ATOM) + ".f()" : ToRust.name(c) + "::f(" + (x.mode == Mode.BORROWED ? "" : "&") + x.at(UNARY) + ")") + "." + name;
        }
        TypeElement at = ownerType(e);
        String self = owner(e);
        return (at == c ? self + ".f()" : ToRust.name(c) + "::f(" + (self.equals("self") || self.equals("it") ? "" : "&") + self + ")") + "." + name;
    }

    X expr(TreePath p) {
        Tree t = p.getLeaf();
        if (!(t instanceof LiteralTree)) {
            Object c = Live.constant(p);
            boolean negative = t instanceof UnaryTree && ((UnaryTree) t).getExpression() instanceof LiteralTree;
            if (c instanceof Boolean || c instanceof Integer && !negative && (t instanceof MethodInvocationTree || element(p) != null && element(p).getKind().isField() && Live.owner(element(p)).endsWith("ServerConfiguration")))
                return new X(c.toString(), Mode.VALUE, ATOM).literal();
        }
        if (t instanceof ParenthesizedTree) return expr(in(p, ((ParenthesizedTree) t).getExpression()));
        if (t instanceof LiteralTree) return literal((LiteralTree) t);
        if (t instanceof IdentifierTree) return identifier(p, (IdentifierTree) t);
        if (t instanceof MemberSelectTree) return select(p, (MemberSelectTree) t);
        if (t instanceof MethodInvocationTree) return call(p, (MethodInvocationTree) t);
        if (t instanceof NewClassTree) return create(p, (NewClassTree) t);
        if (t instanceof NewArrayTree) return array(p, (NewArrayTree) t, type(p));
        if (t instanceof ArrayAccessTree) {
            ArrayAccessTree a = (ArrayAccessTree) t;
            return value(expr(in(p, a.getExpression())).at(ATOM) + ".at(" + own(in(p, a.getIndex()), Live.types.getPrimitiveType(TypeKind.INT)) + ")");
        }
        if (t instanceof BinaryTree) return binary(p, (BinaryTree) t);
        if (t instanceof UnaryTree) {
            UnaryTree u = (UnaryTree) t;
            TreePath of = in(p, u.getExpression());
            switch (t.getKind()) {
                case LOGICAL_COMPLEMENT: return new X("!" + owned(of, Live.types.getPrimitiveType(TypeKind.BOOLEAN)).at(UNARY), Mode.VALUE, UNARY);
                case UNARY_MINUS: { X x = owned(of, type(p)); X y = new X("-" + x.at(UNARY), Mode.VALUE, UNARY); return x.literal ? y.literal() : y; }
                case UNARY_PLUS: return owned(of, type(p));
                case BITWISE_COMPLEMENT: return new X("!" + owned(of, type(p)).at(UNARY), Mode.VALUE, UNARY);
                case PREFIX_INCREMENT: case PREFIX_DECREMENT: return new X("{ " + step(p) + "; " + own(of, type(p)) + " }", Mode.VALUE, BLOCK);
                default: return new X("{ let was = " + own(of, type(of)) + "; " + step(p) + "; was }", Mode.VALUE, BLOCK);
            }
        }
        if (t instanceof AssignmentTree) {
            AssignmentTree a = (AssignmentTree) t;
            TreePath to = bare(in(p, a.getVariable()));
            return new X("{ let given: " + ToRust.type(type(to)) + " = " + own(in(p, a.getExpression()), type(to)) + "; " + store(to, "given.clone()") + "; given }", Mode.VALUE, BLOCK);
        }
        if (t instanceof CompoundAssignmentTree) {
            TreePath to = bare(in(p, ((CompoundAssignmentTree) t).getVariable()));
            return new X("{ " + compound(p) + "; " + own(to, type(to)) + " }", Mode.VALUE, BLOCK);
        }
        if (t instanceof ConditionalExpressionTree) {
            ConditionalExpressionTree c = (ConditionalExpressionTree) t;
            Object known = Live.constant(in(p, c.getCondition()));
            if (known != null) return owned(in(p, (Boolean) known ? c.getTrueExpression() : c.getFalseExpression()), type(p));
            return new X("if " + own(in(p, c.getCondition()), null) + " { " + own(in(p, c.getTrueExpression()), type(p)) + " } else { " + own(in(p, c.getFalseExpression()), type(p)) + " }", Mode.VALUE, BLOCK);
        }
        if (t instanceof TypeCastTree) return cast(p, (TypeCastTree) t);
        if (t instanceof InstanceOfTree) {
            InstanceOfTree i = (InstanceOfTree) t;
            return value(expr(in(p, i.getExpression())).at(ATOM) + ".is::<" + ToRust.type(type(in(p, i.getType()))) + ">()");
        }
        if (t instanceof LambdaExpressionTree || t instanceof MemberReferenceTree) return value(lambda(p, type(p), true));
        ToRust.problem("expression " + t.getKind());
        return value("todo!()");
    }

    X literal(LiteralTree t) {
        Object v = t.getValue();
        if (v == null) return value("null()");
        if (v instanceof String) return value("s(" + ToRust.quote((String) v) + ")");
        if (v instanceof Character) {
            char c = (Character) v;
            return value(c >= 32 && c < 127 ? "ch('" + (c == '\'' || c == '\\' ? "\\" : "") + c + "')" : c + 0 + "_u16");
        }
        if (v instanceof Boolean) return value(v.toString()).literal();
        if (v instanceof Long) return value(v + "_i64").literal();
        if (v instanceof Float) return value(v + "_f32").literal();
        if (v instanceof Double) return value(v.toString().replace("E", "e")).literal();
        return value(v.toString()).literal();
    }

    X variable(Element e) {
        Var v = vars.get(e);
        if (v == null) {
            if (((VariableElement) e).getConstantValue() != null) {
                Object c = ((VariableElement) e).getConstantValue();
                return c instanceof String ? value("s(" + ToRust.quote((String) c) + ")") : c instanceof Character ? value((int) (Character) c + "_u16") : value(c.toString()).literal();
            }
            return value(thisCode + ".f().c_" + ToRust.snake(e.getSimpleName().toString()) + ".get()");
        }
        if (v.deref) return new X("*" + v.name, Mode.VALUE, UNARY);
        return new X(v.name, v.mode, ATOM);
    }

    X identifier(TreePath p, IdentifierTree t) {
        String name = t.getName().toString();
        if (name.equals("this") || name.equals("super")) return self();
        Element e = element(p);
        if (e == null) { ToRust.problem("unknown name " + name); return value(name); }
        if (local(e)) return variable(e);
        return field(p, e);
    }

    X field(TreePath p, Element e) {
        if (e instanceof TypeElement) return value(ToRust.name((TypeElement) e));
        if (e.getKind() == ElementKind.ENUM_CONSTANT) return value(ToRust.type(e.asType()) + "::" + e.getSimpleName());
        if (((VariableElement) e).getConstantValue() != null && e.getModifiers().contains(Modifier.STATIC)) {
            if (!ToRust.ours(e)) {
                Object c = ((VariableElement) e).getConstantValue();
                return c instanceof Integer ? value(c.equals(Integer.MAX_VALUE) ? "i32::MAX" : c.equals(Integer.MIN_VALUE) ? "i32::MIN" : c.toString()) : value(c instanceof Long && c.equals(Long.MAX_VALUE) ? "i64::MAX" : c + "");
            }
            return value(constantPath(e));
        }
        if (!ToRust.ours(e)) return value(Live.owner(e).replaceAll(".*\\.", "") + "::" + e.getSimpleName());
        // A constant of an object. Java writes its value in place.
        if (((VariableElement) e).getConstantValue() instanceof Integer) { String n = ((VariableElement) e).getConstantValue().toString(); return new X(n, Mode.VALUE, n.startsWith("-") ? UNARY : ATOM).literal(); }
        return plain(value(field(p) + ".get()"), e.asType(), type(p));
    }

    X select(TreePath p, MemberSelectTree t) {
        Element e = element(p);
        String name = t.getIdentifier().toString();
        if (name.equals("length") && type(in(p, t.getExpression())) != null && type(in(p, t.getExpression())).getKind() == TypeKind.ARRAY) return value(expr(in(p, t.getExpression())).at(ATOM) + ".len()");
        if (name.equals("class")) {
            TypeMirror of = type(in(p, t.getExpression()));
            return value(ToRust.type(of) + "::CLASS");
        }
        if (name.equals("this")) {
            TypeElement want = (TypeElement) element(in(p, t.getExpression())), at = in.type;
            String code = thisCode;
            while (at != null && at != want) { code += ".f().outer.get()"; at = ClassWriter.outer(at); }
            return code.equals(thisCode) ? self() : value(code);
        }
        if (e == null) { ToRust.problem("unknown name " + t); return value(name); }
        return field(p, e);
    }

    X cast(TreePath p, TypeCastTree t) {
        TreePath of = in(p, t.getExpression());
        TypeMirror from = type(of), to = type(p);
        X x = expr(bare(of));
        if (from.getKind() == TypeKind.NULL) return value("null::<" + ToRust.type(to) + ">()");
        if (from.getKind().isPrimitive() && to.getKind().isPrimitive()) {
            X y = number(x, from.getKind(), to.getKind());
            return y.literal && to.getKind() != TypeKind.INT ? new X(y.code + (y.code.matches(".*[a-z].*") ? "" : "_" + ToRust.type(to)), Mode.VALUE, y.prec) : y;
        }
        if (from.getKind().isPrimitive() || to.getKind().isPrimitive()) return convert(x, from, to);
        if (ToRust.type(from).equals(ToRust.type(to))) return x;
        if (ToRust.types().isSubtype(ToRust.types().erasure(from), ToRust.types().erasure(to))) return convert(x, from, to);
        return value(x.at(ATOM) + ".cast::<" + ToRust.type(to) + ">()");
    }

    /** One part of a text that is put together. */
    String operand(TreePath p) {
        p = bare(p);
        if (p.getLeaf() instanceof LiteralTree && ((LiteralTree) p.getLeaf()).getValue() instanceof String) return ToRust.quote((String) ((LiteralTree) p.getLeaf()).getValue());
        return expr(p).code;
    }

    void operands(TreePath p, List<String> to) {
        TreePath q = p;
        if (p.getLeaf().getKind() == Tree.Kind.PLUS && ToRust.isString(type(p))) {
            BinaryTree b = (BinaryTree) p.getLeaf();
            operands(in(p, b.getLeftOperand()), to);
            to.add(operand(in(p, b.getRightOperand())));
        } else to.add(operand(q));
    }

    static final Map<Tree.Kind, Integer> PREC = Map.ofEntries(Map.entry(Tree.Kind.MULTIPLY, 12), Map.entry(Tree.Kind.DIVIDE, 12), Map.entry(Tree.Kind.REMAINDER, 12), Map.entry(Tree.Kind.PLUS, 11),
        Map.entry(Tree.Kind.MINUS, 11), Map.entry(Tree.Kind.LEFT_SHIFT, 10), Map.entry(Tree.Kind.RIGHT_SHIFT, 10), Map.entry(Tree.Kind.UNSIGNED_RIGHT_SHIFT, 10), Map.entry(Tree.Kind.AND, 9), Map.entry(Tree.Kind.XOR, 8),
        Map.entry(Tree.Kind.OR, 7), Map.entry(Tree.Kind.CONDITIONAL_AND, 5), Map.entry(Tree.Kind.CONDITIONAL_OR, 4));
    static final Map<Tree.Kind, String> SIGNS = Map.ofEntries(Map.entry(Tree.Kind.MULTIPLY, "*"), Map.entry(Tree.Kind.DIVIDE, "/"), Map.entry(Tree.Kind.REMAINDER, "%"), Map.entry(Tree.Kind.PLUS, "+"),
        Map.entry(Tree.Kind.MINUS, "-"), Map.entry(Tree.Kind.LEFT_SHIFT, "<<"), Map.entry(Tree.Kind.RIGHT_SHIFT, ">>"), Map.entry(Tree.Kind.AND, "&"), Map.entry(Tree.Kind.XOR, "^"), Map.entry(Tree.Kind.OR, "|"),
        Map.entry(Tree.Kind.CONDITIONAL_AND, "&&"), Map.entry(Tree.Kind.CONDITIONAL_OR, "||"), Map.entry(Tree.Kind.EQUAL_TO, "=="), Map.entry(Tree.Kind.NOT_EQUAL_TO, "!="), Map.entry(Tree.Kind.LESS_THAN, "<"),
        Map.entry(Tree.Kind.LESS_THAN_EQUAL, "<="), Map.entry(Tree.Kind.GREATER_THAN, ">"), Map.entry(Tree.Kind.GREATER_THAN_EQUAL, ">="));

    X binary(TreePath p, BinaryTree t) {
        TreePath a = in(p, t.getLeftOperand()), b = in(p, t.getRightOperand());
        Tree.Kind kind = t.getKind();
        if (kind == Tree.Kind.PLUS && ToRust.isString(type(p))) {
            List<String> all = new ArrayList<>();
            operands(p, all);
            return value("cat!(" + String.join(", ", all) + ")");
        }
        String sign = SIGNS.get(kind);
        if (kind == Tree.Kind.CONDITIONAL_AND || kind == Tree.Kind.CONDITIONAL_OR) {
            Object x = Live.constant(a), y = Live.constant(b);
            if (x != null) return owned(b, null);
            if (y != null) return owned(a, null);
            int prec = PREC.get(kind);
            return new X(owned(a, null).at(prec) + " " + sign + " " + owned(b, null).at(prec + 1), Mode.VALUE, prec);
        }
        TypeMirror ta = type(bare(a)), tb = type(bare(b));
        boolean compare = !PREC.containsKey(kind);
        if (kind == Tree.Kind.EQUAL_TO || kind == Tree.Kind.NOT_EQUAL_TO) {
            boolean not = kind == Tree.Kind.NOT_EQUAL_TO;
            if (ta.getKind() == TypeKind.NULL || tb.getKind() == TypeKind.NULL) {
                X x = expr(bare(ta.getKind() == TypeKind.NULL ? b : a));
                return not ? new X("!" + x.at(ATOM) + ".is_null()", Mode.VALUE, UNARY) : value(x.at(ATOM) + ".is_null()");
            }
            if (!ta.getKind().isPrimitive() && !tb.getKind().isPrimitive()) {
                if (ToRust.isEnum(ta) && ToRust.isEnum(tb)) return new X(expr(a).at(7) + " " + sign + " " + expr(b).at(7), Mode.VALUE, 6);
                X x = expr(bare(a)), y = expr(bare(b));
                boolean objects = !ToRust.type(ta).equals(ToRust.type(tb)) && !(ToRust.handle(ta) && ToRust.handle(tb));
                String code = objects ? x.at(ATOM) + ".obj().same(&" + y.at(ATOM) + ".obj())" : x.at(ATOM) + ".same(" + (y.mode == Mode.BORROWED ? "" : "&") + y.at(UNARY) + ")";
                return not ? new X("!" + code, Mode.VALUE, UNARY) : value(code);
            }
        }
        TypeMirror ua = unboxed(ta), ub = unboxed(tb);
        if (!ua.getKind().isPrimitive()) ua = ub;
        if (!ub.getKind().isPrimitive()) ub = ua;
        if (kind == Tree.Kind.LEFT_SHIFT || kind == Tree.Kind.RIGHT_SHIFT || kind == Tree.Kind.UNSIGNED_RIGHT_SHIFT) {
            TypeMirror wide = ToRust.unaryPromote(ua);
            X x = owned(a, wide), y = owned(b, ub);
            if (kind != Tree.Kind.UNSIGNED_RIGHT_SHIFT) return new X(x.at(UNARY) + " " + sign + " " + y.at(11), Mode.VALUE, 10);
            String signed = ToRust.type(wide);
            return new X("(" + x.at(UNARY) + " as " + signed.replace('i', 'u') + " >> " + y.at(11) + ") as " + signed, Mode.VALUE, CAST);
        }
        TypeMirror wide = ua.getKind() == TypeKind.BOOLEAN ? ua : ToRust.promote(ua, ub);
        X x = owned(a, wide), y = owned(b, wide);
        int prec = compare ? 6 : PREC.get(kind);
        return new X(x.at(compare ? 7 : prec) + " " + sign + " " + y.at(prec + 1), Mode.VALUE, prec);
    }

    X array(TreePath p, NewArrayTree t, TypeMirror type) {
        TypeMirror item = ((ArrayType) type).getComponentType();
        if (t.getInitializers() != null) {
            List<String> all = new ArrayList<>();
            for (ExpressionTree e : t.getInitializers()) {
                TreePath q = in(p, e);
                all.add(e instanceof NewArrayTree && ((NewArrayTree) e).getType() == null ? array(q, (NewArrayTree) e, item).code : own(q, item));
            }
            if (all.isEmpty()) return value("Array::<" + ToRust.type(item) + ">::new(0)");
            return value(item.getKind() == TypeKind.BYTE || item.getKind() == TypeKind.LONG || item.getKind() == TypeKind.SHORT || item.getKind() == TypeKind.DOUBLE
                ? "Array::<" + ToRust.type(item) + ">::of([" + String.join(", ", all) + "])" : "arr!([" + String.join(", ", all) + "])");
        }
        return value(sized(p, t, 0, type));
    }

    String sized(TreePath p, NewArrayTree t, int at, TypeMirror type) {
        TypeMirror item = ((ArrayType) type).getComponentType();
        String size = own(in(p, t.getDimensions().get(at)), Live.types.getPrimitiveType(TypeKind.INT));
        if (at + 1 == t.getDimensions().size()) return "Array::<" + ToRust.type(item) + ">::new(" + size + ")";
        return "Array::filled(" + size + ", || " + sized(p, t, at + 1, item) + ")";
    }

    // ---- calls

    /** The arguments of a call, as its parameters want them. */
    List<String> arguments(TreePath p, List<? extends ExpressionTree> given, ExecutableElement e, ExecutableType as) {
        List<String> all = new ArrayList<>();
        List<? extends VariableElement> params = e.getParameters();
        List<? extends TypeMirror> types = as != null ? as.getParameterTypes() : params.stream().map(VariableElement::asType).collect(Collectors.toList());
        for (int i = 0; i < params.size(); i++) {
            TypeMirror declared = params.get(i).asType(), type = i < types.size() ? types.get(i) : declared;
            if (e.isVarArgs() && i == params.size() - 1) {
                TypeMirror item = ((ArrayType) (type.getKind() == TypeKind.ARRAY ? type : declared)).getComponentType();
                boolean whole = given.size() == params.size() && (type(in(p, given.get(i))).getKind() == TypeKind.ARRAY && ((ArrayType) type(in(p, given.get(i)))).getComponentType().getKind() == TypeKind.ARRAY == (item.getKind() == TypeKind.ARRAY)
                    && (item.getKind().isPrimitive() || !((ArrayType) type(in(p, given.get(i)))).getComponentType().getKind().isPrimitive()));
                if (!whole) {
                    List<String> rest = new ArrayList<>();
                    for (int j = i; j < given.size(); j++) rest.add(own(in(p, given.get(j)), item));
                    all.add(rest.isEmpty() ? "&Array::<" + ToRust.type(item) + ">::new(0)" : "&arr!([" + String.join(", ", rest) + "])");
                    break;
                }
            }
            all.add(argument(in(p, given.get(i)), declared, type));
        }
        return all;
    }

    String argument(TreePath p, TypeMirror declared, TypeMirror type) {
        if (lost(declared)) return borrowed(p, ToRust.types().erasure(declared));
        if (declared.getKind() == TypeKind.TYPEVAR) {
            if (type(bare(p)).getKind() == TypeKind.NULL) return "&null::<" + ToRust.type(type) + ">()";
            X x = owned(p, type);
            TreePath q = bare(p);
            if (!(q.getLeaf() instanceof LambdaExpressionTree) && !ToRust.copy(type)) return borrowed(p, type);
            return "&" + x.at(UNARY);
        }
        return ToRust.copy(declared) ? own(p, type) : borrowed(p, type);
    }

    static TypeMirror argument(TypeMirror of, String above, int i) {
        TypeElement e = Live.elements.getTypeElement(above);
        TypeMirror raw = ToRust.types().erasure(e.asType());
        List<TypeMirror> all = new ArrayList<>(List.of(of));
        if (of.getKind() == TypeKind.TYPEVAR) all.add(((TypeVariable) of).getUpperBound());
        for (TypeMirror t : new ArrayList<>(all)) all.addAll(Live.supers(t));
        for (TypeMirror t : all) if (t.getKind() == TypeKind.DECLARED && ToRust.types().isSameType(ToRust.types().erasure(t), raw)) {
            List<? extends TypeMirror> args = ((DeclaredType) t).getTypeArguments();
            return args.size() > i ? args.get(i) : null;
        }
        return null;
    }

    String constructorCall(TreePath p, boolean own) {
        ExecutableElement e = (ExecutableElement) element(p);
        TypeElement c = ToRust.above(e);
        if (!ToRust.ours(c)) return "";
        MethodInvocationTree t = (MethodInvocationTree) p.getLeaf();
        String n = ToRust.name(e).replaceFirst("new", "init");
        String args = String.join(", ", arguments(p, t.getArguments(), e, null));
        if (!own && ClassWriter.outer(c) != null) line("self.up::<" + ToRust.name(c) + ">().f().outer.set(" + (thisCode.equals("self") ? "self.f().outer.get()" : "outer") + ".up());");
        return own ? "self." + n + "(" + args + ");" : ToRust.name(c) + "::" + n + "(self" + (args.isEmpty() ? "" : ", " + args) + ");";
    }

    String enumConstant(TreePath p) {
        NewClassTree t = (NewClassTree) p.getLeaf();
        ExecutableElement e = (ExecutableElement) element(p);
        if (t.getClassBody() != null) ToRust.problem("an enum constant with a body: " + in.type);
        return "it." + ToRust.name(e).replaceFirst("new", "init") + "(" + String.join(", ", arguments(p, t.getArguments(), e, null)) + ")";
    }

    X create(TreePath p, NewClassTree t) {
        ExecutableElement e = (ExecutableElement) element(p);
        TypeMirror type = type(p);
        TypeElement c = ToRust.above(e);
        if (t.getClassBody() != null) {
            c = (TypeElement) element(in(p, t.getClassBody()));
            if (!ToRust.ours(ToRust.types().asElement(c.getSuperclass())) && c.getInterfaces().isEmpty() && !ToRust.types().asElement(c.getSuperclass()).toString().equals("java.lang.Object")) {
                // new HashMap<>() {{ put(a, b); }}
                MethodWriter w = new MethodWriter(in, null);
                w.vars.putAll(vars);
                w.thisCode = "it";
                w.thisOwned = true;
                w.selfType = c.getSuperclass();
                w.depth = depth + 1;
                TreePath bp = in(p, t.getClassBody());
                for (Tree m : t.getClassBody().getMembers()) if (m instanceof BlockTree) w.statements(in(bp, m), ((BlockTree) m).getStatements());
                return new X("{\n" + "    ".repeat(depth + 1) + "let it = " + ToRust.type(c.getSuperclass()).replaceFirst("<", "::<") + "::new();\n" + w.out + "    ".repeat(depth + 1) + "it\n" + "    ".repeat(depth) + "}", Mode.VALUE, BLOCK);
            }
            for (Element m : c.getEnclosedElements()) if (m.getKind() == ElementKind.CONSTRUCTOR) e = (ExecutableElement) m;
        }
        ExecutableType as = e.asType() instanceof ExecutableType && c.getTypeParameters().isEmpty() ? null : (ExecutableType) ToRust.types().asMemberOf((DeclaredType) type, e);
        if (ToRust.throwable(type) && ToRust.ours(c) && t.getArguments().size() == 3 && type(in(p, t.getArguments().get(0))).getKind().isPrimitive()) {
            // PriceMismatchException: two numbers and a text.
            return value("Throwable::with(" + ToRust.quote(simple(type)) + ", " + own(in(p, t.getArguments().get(2)), null).replaceFirst("^", "&") + ", [" + own(in(p, t.getArguments().get(0)), null) + ", " + own(in(p, t.getArguments().get(1)), null) + "])");
        }
        if (ToRust.throwable(type)) {
            List<String> args = t.getArguments().stream().filter(a -> !ToRust.throwable(type(in(p, a)))).map(a -> own(in(p, a), Live.elements.getTypeElement("java.lang.Object").asType())).collect(Collectors.toList());
            return value("Throwable::new(" + ToRust.quote(simple(type)) + ", " + (args.isEmpty() ? "&null()" : "&" + args.get(t.getArguments().size() == 3 ? 1 : 0) + ".text()") + ")");
        }
        List<String> args = arguments(p, t.getArguments(), e, as);
        if (!ToRust.ours(c)) {
            String name = ToRust.type(type).replaceFirst("<", "::<");
            String java = c.getSimpleName().toString();
            if (java.equals("CopyOnWriteArrayList") && args.isEmpty()) return value(name + "::copy_on_write()");
            if (java.equals("TreeMap")) return value(name + (args.isEmpty() ? "::sorted()" : args.get(0).contains("reverse_order") ? "::sorted_down()" : "::sorted_by(" + args.get(0) + ")"));
            String erased = ToRust.erased(e);
            return value(name + "::new" + (erased.isEmpty() || erased.equals("int") && name.matches("(List|Map|Set).*") ? "()" : "_" + erased + "(" + String.join(", ", args) + ")"));
        }
        List<String> before = new ArrayList<>();
        TypeElement outer = ClassWriter.outer(c);
        if (outer != null) {
            if (t.getEnclosingExpression() != null) before.add(borrowed(in(p, t.getEnclosingExpression()), outer.asType()));
            else {
                String code = thisCode;
                TypeElement at = in.type;
                while (at != null && !ToRust.types().isSubtype(ToRust.types().erasure(at.asType()), ToRust.types().erasure(outer.asType()))) { code += ".f().outer.get()"; at = ClassWriter.outer(at); }
                before.add(code.equals("self") ? "self" : "&" + code);
            }
        }
        for (VariableElement v : ClassWriter.captures(c)) {
            X x = variable(v);
            before.add(ToRust.copy(v.asType()) ? x.code : x.mode == Mode.BORROWED ? x.code : "&" + x.code);
        }
        before.addAll(args);
        return value(ToRust.name(c) + "::" + ToRust.name(e) + "(" + String.join(", ", before) + ")");
    }

    X call(TreePath p, MethodInvocationTree t) {
        ExecutableElement e = (ExecutableElement) element(p);
        ExpressionTree select = t.getMethodSelect();
        TreePath sp = in(p, select);
        TypeMirror st = type(sp);
        ExecutableType as = st instanceof ExecutableType ? (ExecutableType) st : null;
        TypeElement c = ToRust.above(e);
        TreePath of = select instanceof MemberSelectTree ? bare(in(sp, ((MemberSelectTree) select).getExpression())) : null;
        if (!ToRust.ours(c)) return library(p, t, e, as, c, of);
        if (e.toString().equals("equals(java.lang.Object)") && !(of != null && of.getLeaf().toString().equals("super")))
            return value((of == null ? owner(e) : expr(of).at(ATOM)) + ".obj().equals(" + String.join(", ", arguments(p, t.getArguments(), e, as)) + ")");
        if (ToRust.later.contains(e)) {
            X x = plain(called(p, t, e, as, c, of), e.getReturnType(), type(p));
            return value(waiting() ? x.code + ".await" : "at_once(" + x.code + ")");
        }
        return plain(called(p, t, e, as, c, of), e.getReturnType(), type(p));
    }

    /** Whether this is the T of a class that is without one in Rust. */
    static boolean lost(TypeMirror declared) {
        if (declared.getKind() != TypeKind.TYPEVAR) return false;
        Element of = ((TypeVariable) declared).asElement().getEnclosingElement();
        return of instanceof TypeElement && ToRust.ours(of) && !ToRust.GENERIC.contains(of.getSimpleName().toString());
    }

    static X plain(X x, TypeMirror declared, TypeMirror known) {
        if (!lost(declared) || ToRust.type(declared).equals(ToRust.type(known))) return x;
        return value(x.at(ATOM) + (ToRust.type(declared).equals("Object") ? ".cast::<" + ToRust.type(known) + ">()" : ".up::<" + ToRust.type(known) + ">()"));
    }

    boolean waiting() { return method != null && ToRust.later.contains(method); }

    X called(TreePath p, MethodInvocationTree t, ExecutableElement e, ExecutableType as, TypeElement c, TreePath of) {
        boolean fixed = e.getModifiers().contains(Modifier.STATIC);
        String wait = "";
        String name = ToRust.name(e);
        String args = String.join(", ", arguments(p, t.getArguments(), e, as));
        ToRust.need(c);
        // Only what is done with the result says of which type it is.
        TypeMirror back = e.getReturnType();
        if (back.getKind() == TypeKind.TYPEVAR && !e.getTypeParameters().isEmpty() && e.getParameters().stream().noneMatch(v -> v.asType().toString().contains(back.toString()))) name += "::<" + ToRust.type(as.getReturnType()) + ">";
        if (fixed) return value(ToRust.name(c) + "::" + name + "(" + args + ")" + wait);
        if (of != null && of.getLeaf().toString().equals("super")) {
            String body = ToRust.dispatched(e) ? ToRust.snake(ToRust.name(c)) + "_" + name : name;
            return value(ToRust.name(c) + "::" + body + "(" + (thisOwned ? "&" : "") + thisCode + (args.isEmpty() ? "" : ", " + args) + ")" + wait);
        }
        String recv;
        TypeMirror rt;
        X x;
        if (of == null) { recv = owner(e); rt = ownerType(e).asType(); x = recv.equals(thisCode) ? self() : value(recv); }
        else { x = expr(of); recv = x.at(ATOM); rt = type(of); }
        // Several classes on the way up may have a method of this name in Rust.
        TypeElement at = (TypeElement) ToRust.types().asElement(ToRust.types().erasure(rt));
        boolean clash = false;
        for (TypeElement k = at; k != null && k != c; k = (TypeElement) ToRust.types().asElement(k.getSuperclass())) {
            for (ExecutableElement m : ElementFilter.methodsIn(k.getEnclosedElements())) {
                if (Live.live.contains(m) && ToRust.name(m).equals(name) && !m.equals(e)) clash = true;
            }
        }
        boolean viaInterface = c.getKind() == ElementKind.INTERFACE && at != c;
        if (viaInterface) return value(recv + ".up::<" + ToRust.name(c) + ">()." + name + "(" + args + ")" + wait);
        if (clash) return value(ToRust.name(c) + "::" + name + "(" + (x.mode == Mode.BORROWED ? "" : "&") + recv + (args.isEmpty() ? "" : ", " + args) + ")" + wait);
        return value(recv + "." + name + "(" + args + ")" + wait);
    }

    static final Map<String, String> LIBRARY = new HashMap<>();
    static {
        String[] all = {"remove(int)", "remove_at", "add(int,E)", "insert", "substring(int)", "substring_from", "indexOf(int)", "index_of_char", "of(T)", "of", "indexOf(java.lang.String)", "index_of",
            "replace(char,char)", "replace_char", "toArray(java.util.function.IntFunction<A[]>)", "to_array", "toString()", "text", "hashCode()", "hash_code", "nextInt(int)", "below", "nextInt()", "next_int",
            "getClass()", "class", "remove()", "remove_last", "listIterator()", "iterator", "round(float)", "round_f32", "stream(T[])", "stream", "remove(java.lang.Object,java.lang.Object)", "remove_pair", "parseInt(java.lang.String,int)", "parse_int_radix",
            "getBytes(java.lang.String)", "get_bytes_in", "getBytes(java.nio.charset.Charset)", "get_bytes_in", "indexOf(java.lang.String,int)", "index_of_from"};
        for (int i = 0; i < all.length; i += 2) LIBRARY.put(all[i], all[i + 1]);
    }

    X library(TreePath p, MethodInvocationTree t, ExecutableElement e, ExecutableType as, TypeElement c, TreePath of) {
        String java = e.getSimpleName().toString(), owner = c.getSimpleName().toString();
        List<? extends ExpressionTree> given = t.getArguments();
        String name = LIBRARY.getOrDefault(e.toString().replaceAll("^<.*?>", ""), ToRust.snake(java));
        if (e.getModifiers().contains(Modifier.STATIC)) {
            if (owner.equals("Math") && !java.equals("random") && !java.equals("round") && !java.equals("toIntExact")) {
                List<String> args = new ArrayList<>();
                for (int i = 0; i < given.size(); i++) args.add(own(in(p, given.get(i)), as.getParameterTypes().get(i)));
                return value(ToRust.type(as.getParameterTypes().get(0)) + "::" + (java.equals("pow") ? "powf" : name) + "(" + String.join(", ", args) + ")");
            }
            if (java.equals("valueOf") && List.of("Integer", "Long", "Boolean", "Byte", "Short", "Character", "Double").contains(owner) && as.getParameterTypes().get(0).getKind().isPrimitive())
                return value("Some(" + own(in(p, given.get(0)), as.getParameterTypes().get(0)) + ")");
            List<String> args = new ArrayList<>();
            for (int i = 0; i < arguments(p, given, e, as).size(); i++) {
                TypeMirror d = e.getParameters().get(Math.min(i, e.getParameters().size() - 1)).asType();
                boolean lambda = i < given.size() && (bare(in(p, given.get(i))).getLeaf() instanceof LambdaExpressionTree || bare(in(p, given.get(i))).getLeaf() instanceof MemberReferenceTree);
                args.add(lambda ? lambda(bare(in(p, given.get(i))), as.getParameterTypes().get(i), false) : arguments(p, given, e, as).get(i));
            }
            // A list made from an array is that array, seen as a list.
            if (java.equals("rotate") && given.get(0).toString().startsWith("Arrays.asList(")) {
                return value("Arrays::rotate(" + borrowed(in(in(p, given.get(0)), ((MethodInvocationTree) given.get(0)).getArguments().get(0)), null) + ", " + own(in(p, given.get(1)), null) + ")");
            }
            if (owner.equals("ImmutableSet") && java.equals("of")) {
                TypeMirror item = ((DeclaredType) as.getReturnType()).getTypeArguments().get(0);
                return value("ImmutableSet::of(&[" + given.stream().map(g -> own(in(p, g), item)).collect(Collectors.joining(", ")) + "])");
            }
            if (java.equals("arraycopy")) args = given.stream().map(g -> { TreePath q = in(p, g); return type(q).getKind() == TypeKind.ARRAY ? borrowed(q, type(q)) : own(q, null); }).collect(Collectors.toList());
            if (owner.equals("String")) owner = "Str";
            if (owner.equals("UUID")) owner = "Uuid";
            if (owner.equals("Array")) owner = "Reflect";
            if (List.of("valueOf").contains(java) && owner.equals("Str")) return value("Str::of(&" + owned(in(p, given.get(0)), null).at(UNARY) + ")");
            String generic = given.isEmpty() && ToRust.type(as.getReturnType()).contains("<") ? "::<" + ToRust.type(as.getReturnType()).replaceFirst("^\\w+<", "") : "";
            if (!generic.isEmpty() && owner.equals("Optional")) return value("Optional" + generic + "::" + name + "()");
            return value(owner + "::" + name + "(" + String.join(", ", args) + ")");
        }
        X x = of == null ? value(owner(e)) : expr(of);
        TypeMirror rt = of == null ? selfType != null ? selfType : in.type.asType() : type(of);
        String recv = x.at(ATOM), kind = ToRust.type(rt);
        // Calls on what is a plain value in Rust.
        if (java.equals("equals") && given.size() == 1) {
            TypeMirror other = type(bare(in(p, given.get(0))));
            if (kind.equals(ToRust.type(other))) return value(recv + ".equals(" + (expr(bare(in(p, given.get(0)))).mode == Mode.BORROWED ? "" : "&") + expr(bare(in(p, given.get(0)))).at(UNARY) + ")");
            if (ToRust.boxed(rt) && other.getKind().isPrimitive() && unboxed(rt).getKind() == other.getKind()) return value(recv + ".equals(&" + own(in(p, given.get(0)), rt) + ")");
            return value((rt.getKind().isPrimitive() ? recv : recv) + ".obj().equals(&" + own(in(p, given.get(0)), Live.elements.getTypeElement("java.lang.Object").asType()) + ")");
        }
        if (ToRust.boxed(rt) && java.endsWith("Value")) {
            return convert(value(recv + ".unwrap()"), unboxed(rt), e.getReturnType());
        }
        if (of != null && !rt.toString().matches("java\\.(lang\\.StringBu|io\\.StringWriter).*") && given.isEmpty() && (java.equals("toString") || java.equals("hashCode"))) return value(recv + ".known()." + name + "()");
        if (java.equals("name") && ToRust.isEnum(rt)) return value(recv + ".name_of()");
        if (java.equals("ordinal")) return value(recv + ".ordinal()");
        if (java.equals("run") && kind.equals("Runnable")) return value(recv + ".run()");
        if (java.equals("clone") && rt.getKind() == TypeKind.ARRAY) return value(recv + ".copy()");
        if (java.equals("append") || java.equals("insert") && kind.equals("StringBuilder")) {
            List<String> args = given.stream().map(g -> { X y = expr(bare(in(p, g))); String text = operand(in(p, g)); return text.startsWith("\"") ? text : y.mode == Mode.BORROWED ? y.code : "&" + (y.literal ? typed(y, type(bare(in(p, g)))) : y.at(UNARY)); }).collect(Collectors.toList());
            if (java.equals("insert")) args.set(0, own(in(p, given.get(0)), null));
            return value(recv + "." + java + "(" + String.join(", ", args) + ")");
        }
        List<String> args = new ArrayList<>();
        for (int i = 0; i < given.size(); i++) {
            TreePath g = bare(in(p, given.get(i)));
            if (g.getLeaf() instanceof LambdaExpressionTree || g.getLeaf() instanceof MemberReferenceTree) { args.add(lambda(g, as.getParameterTypes().get(i), false)); continue; }
            TypeMirror declared = e.getParameters().get(Math.min(i, e.getParameters().size() - 1)).asType();
            // "Object" where the collection knows better.
            if (declared.toString().equals("java.lang.Object") && kind.matches("(List|Set|Map|Multimap)<.*")) {
                boolean map = kind.startsWith("M");
                List<? extends TypeMirror> known = ((DeclaredType) rt).getTypeArguments();
                TypeMirror want = map ? java.equals("containsValue") || i == 1 ? known.get(1) : known.get(0) : argument(rt, "java.lang.Iterable", 0);
                if (want != null) { args.add(argument(g, Live.elements.getTypeElement("java.util.List").getTypeParameters().get(0).asType(), want)); continue; }
            }
            if (e.isVarArgs() && i == e.getParameters().size() - 1) { args = arguments(p, given, e, as); break; }
            args.add(argument(g, declared, as.getParameterTypes().get(i)));
        }
        if (java.equals("toArray")) {
            // An array that the caller holds on to is filled. A new one is the same as the answer.
            if (given.size() == 1 && bare(in(p, given.get(0))).getLeaf() instanceof IdentifierTree) name = "to_array_in"; else args.clear();
        }
        return value(recv + "." + name + "(" + String.join(", ", args) + ")");
    }

    // ---- functions as values

    String lambda(TreePath p, TypeMirror target, boolean kept) {
        String kind = target == null ? "" : ToRust.type(target).replaceAll("<.*", "");
        ExecutableElement one = null;
        TypeElement fn = (TypeElement) ToRust.types().asElement(target);
        List<TypeElement> all = new ArrayList<>(List.of(fn));
        all.addAll(ToRust.supers(fn));
        for (TypeElement k : all) for (ExecutableElement m : ElementFilter.methodsIn(k.getEnclosedElements())) {
            if (one == null && m.getModifiers().contains(Modifier.ABSTRACT) && ClassWriter.objectMethod(m) == null) one = m;
        }
        boolean ours = ToRust.ours(fn) && !kind.equals("Runnable");
        if (ours) ToRust.problem("a function for the class " + kind);
        ExecutableType shape = (ExecutableType) ToRust.types().asMemberOf((DeclaredType) target, one);
        TypeMirror back = shape.getReturnType();
        if (back.getKind() == TypeKind.TYPEVAR && back.toString().startsWith("capture") && ((TypeVariable) back).getUpperBound().getKind() == TypeKind.DECLARED) back = ((TypeVariable) back).getUpperBound();
        if (back.getKind() == TypeKind.WILDCARD) back = ((WildcardType) back).getExtendsBound();
        if (back != null && (back.getKind() == TypeKind.TYPEVAR || back.toString().equals("java.lang.Object"))) back = null;
        if (p.getLeaf() instanceof MemberReferenceTree) {
            MemberReferenceTree r = (MemberReferenceTree) p.getLeaf();
            ExecutableElement m = (ExecutableElement) element(p);
            Element on = element(in(p, r.getQualifierExpression()));
            String name = m == null ? "" : ToRust.ours(m) ? ToRust.name(m) : ToRust.snake(m.getSimpleName().toString());
            if (type(in(p, r.getQualifierExpression())).getKind() == TypeKind.ARRAY) return "|n| Array::new(n)";
            boolean fixed = m.getModifiers().contains(Modifier.STATIC), typeName = on instanceof TypeElement;
            if (shape.getParameterTypes().isEmpty()) {
                String call = fixed ? ToRust.name(ToRust.above(m)) + "::" + name + "()" : "it." + name + "()";
                String code = fixed ? "|| " + call : "{ let it = " + own(in(p, r.getQualifierExpression()), null) + "; move || " + call + " }";
                return kind.equals("Runnable") ? "Runnable::new(" + code + ")" : code;
            }
            if (fixed) return "|x| " + (ToRust.ours(m) ? ToRust.name(ToRust.above(m)) : Live.owner(m).replaceAll(".*\\.", "")) + "::" + name + "(x)";
            if (typeName) return "|x| x." + name + "()";
            return "|x| " + expr(in(p, r.getQualifierExpression())).at(ATOM) + "." + name + "(x)";
        }
        LambdaExpressionTree t = (LambdaExpressionTree) p.getLeaf();
        if (waits(in(p, t.getBody()))) ToRust.problem("a function that waits in " + in.type);
        if (ours) return "todo!()";
        MethodWriter w = new MethodWriter(in, null);
        w.assigned = assigned;
        w.vars.putAll(vars);
        w.labels = labels + 100;
        w.returns = back;
        w.depth = depth + 1;
        List<String> copies = new ArrayList<>();
        if (kept) {
            for (VariableElement v : ClassWriter.free(p)) {
                if (!vars.containsKey(v)) continue;
                Var old = vars.get(v);
                w.vars.put(v, new Var(old.name, Mode.PLACE));
                if (!ToRust.copy(v.asType())) copies.add("let " + old.name + " = " + old.name + ".clone();");
            }
            if (usesThis(in(p, t.getBody()))) {
                copies.add("let this = " + thisCode + ".clone();");
                w.thisCode = "this";
                w.thisOwned = true;
            }
        } else { w.thisCode = thisCode; w.thisOwned = thisOwned; }
        List<String> params = new ArrayList<>();
        for (int i = 0; i < t.getParameters().size(); i++) {
            Element v = element(in(p, t.getParameters().get(i)));
            TypeMirror declared = one.getParameters().get(i).asType();
            Var var = w.declare(v, declared.getKind().isPrimitive() ? Mode.PLACE : Mode.BORROWED);
            var.deref = !declared.getKind().isPrimitive() && ToRust.copy(v.asType());
            params.add(var.name + ": " + (declared.getKind().isPrimitive() ? "" : "&") + ToRust.type(v.asType()));
        }
        String head = "|" + String.join(", ", params) + "| ";
        String body;
        if (t.getBodyKind() == LambdaExpressionTree.BodyKind.EXPRESSION) {
            TreePath bp = in(p, t.getBody());
            if (back != null && back.getKind() == TypeKind.VOID) {
                w.depth = 0;
                w.effect(bp);
                body = "{ " + w.out.toString().strip() + " }";
            } else body = w.own(bp, back == null ? type(bp) : back);
        } else {
            w.prepare(in(p, t.getBody()));
            if (back == null) {
                TypeMirror[] found = {null};
                new TreePathScanner<Void, Void>() {
                    @Override public Void visitReturn(ReturnTree r, Void v) { if (r.getExpression() != null && found[0] == null) found[0] = type(in(getCurrentPath(), r.getExpression())); return null; }
                    @Override public Void visitLambdaExpression(LambdaExpressionTree r, Void v) { return null; }
                }.scan(in(p, t.getBody()), null);
                w.returns = found[0];
            }
            w.statements(in(p, t.getBody()), ((BlockTree) t.getBody()).getStatements());
            body = "{\n" + w.out + "    ".repeat(depth) + "}";
        }
        if (!kept) return head + body;
        return kind + "::new(" + (copies.isEmpty() ? "move " + head + body : "{ " + String.join(" ", copies) + " move " + head + body + " }") + ")";
    }

    boolean usesThis(TreePath p) {
        boolean[] found = {false};
        new Live.Walk() {
            @Override public Void visitIdentifier(IdentifierTree t, Void v) {
                Element e = element(getCurrentPath());
                String n = t.getName().toString();
                if (n.equals("this") || n.equals("super")) found[0] = true;
                if (e != null && !(e instanceof TypeElement) && !local(e) && e.getKind() != ElementKind.PACKAGE && !e.getModifiers().contains(Modifier.STATIC)) found[0] = true;
                if (e != null && local(e) && !vars.containsKey(e) && ClassWriter.captures(in.type).contains(e)) found[0] = true;
                return null;
            }
        }.scan(p, null);
        return found[0];
    }
}
