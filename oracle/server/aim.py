"""Reads what has to be true for a place in the original's scripts to run: the conditions around it, and around whatever
calls the method that it is in, back to where a player's action begins. For explore.py.

It is no proof, only a good guess: what it cannot read it leaves out, and explore.py sees what ran.
"""
import bisect, re

SKILLS = "ATTACK DEFENSE STRENGTH HITS RANGED PRAYER MAGIC COOKING WOODCUTTING FLETCHING FISHING FIREMAKING CRAFTING SMITHING MINING HERBLAW AGILITY THIEVING".split()
HIDE = re.compile(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])\'', re.S)
METHOD = re.compile(r"(?:public|private|protected|static|final|void|int|boolean|String|Item|Npc|Player)\b[^;=(){}\n]*?\b(\w+)\s*\(([^;{}()]*)\)\s*(?:throws \w+\s*)?\{")
FLIP = {"==": "!=", "!=": "==", ">": "<=", "<=": ">", "<": ">=", ">=": "<"}


def split(text, by):
    """Splits at what stands outside all brackets and texts."""
    parts, depth, start, i, quoted = [], 0, 0, 0, False
    while i < len(text):
        c = text[i]
        if quoted:
            i += 1 if c != "\\" else 2
            quoted = c != '"'
            continue
        quoted = c == '"'
        depth += (c in "([{") - (c in ")]}")
        if depth == 0 and text.startswith(by, i):
            parts.append(text[start:i])
            i += len(by)
            start = i
            continue
        i += 1
    return parts + [text[start:]]


def bare(text):
    """Without brackets around all of it."""
    text = text.strip()
    while text.startswith("(") and text.endswith(")"):
        depth = 0
        for i, c in enumerate(text):
            depth += (c == "(") - (c == ")")
            if depth == 0:
                break
        if i != len(text) - 1:
            break
        text = text[1:-1].strip()
    return text


class Source:
    def __init__(self, text):
        self.text = text
        self.plain = HIDE.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), text)
        self.ends, self.starts, stack = {}, {}, []
        for i, c in enumerate(self.plain):
            if c in "({":
                stack.append(i)
            elif c in ")}" and stack:
                self.ends[stack[-1]] = i
                self.starts[i] = stack.pop()
        self.blocks = sorted(i for i in self.ends if self.plain[i] == "{")
        self.methods = [(m.start(1), m[1], [p.split()[-1] for p in m[2].split(",") if p.strip()], m.end() - 1) for m in METHOD.finditer(self.plain) if m[1] not in ("if", "for", "while", "switch", "catch") and m.end() - 1 in self.ends]
        self.numbers = {n: v for n, v in re.findall(r"\b([A-Z][A-Z_0-9]+)\s*=\s*(-?\d+|\w+\.\w+\.id\(\))\s*[;,]", self.plain)}
        self.lists = {n: v for n, v in re.findall(r"\b(\w+)\s*=\s*(?:new \w+\[\]\s*)?\{([^{}]*)\}\s*;", self.plain)}
        self.quest = (re.search(r"int getQuestId\(\)\s*\{\s*return Quests\.(\w+)", self.plain) or [None, None])[1]
        self.calls = {}

    def around(self, at):
        """The blocks around a place, the outermost first."""
        return [b for b in self.blocks[:bisect.bisect_left(self.blocks, at)] if self.ends[b] > at]

    def method(self, at):
        """The outermost method around a place."""
        for start, name, params, body in self.methods:
            if body < at < self.ends[body]:
                return start, name, params, body
        return None

    def sites(self, name):
        if name not in self.calls:
            self.calls[name] = [m.start(1) for m in re.finditer(rf"(?<![\w.])(?:this\.)?({name})\s*\(", self.plain) if m.start(1) not in {s for s, *_ in self.methods}]
        return self.calls[name]

    def before(self, at):
        """Where the statement begins that a place is in or that a block belongs to."""
        i = at - 1
        while i >= 0:
            c = self.plain[i]
            if c == ")":
                i = self.starts.get(i, i)
            elif c in ";{}":
                return i + 1
            i -= 1
        return 0

    def conditions(self, body, at):
        """What must hold between the beginning of a method and a place in it: (condition, whether it holds) or (switch, labels)."""
        out = []
        blocks = [b for b in self.around(at) if b > body]
        for block in [body] + blocks:
            if block != body:
                self.head(self.before(block), block, out)
            head = self.before(block)
            switch = re.match(r"\s*(?:case\b[^:]*:\s*|default\s*:\s*)*switch\s*\(", self.plain[head:block]) if block != body else None
            if switch:
                open_ = head + switch.end() - 1
                inside = [m for m in re.finditer(r"\b(?:case\s+([^:;{}]+?)|default)\s*:", self.plain[block:at]) if self.around(block + m.start())[-1] == block]
                if inside:
                    labels = [inside[-1][1]]
                    for a, b in zip(reversed(inside[:-1]), reversed(inside)):
                        if self.plain[block + a.end():block + b.start()].strip():
                            break
                        labels.append(a[1])
                    every = [m[1] for m in re.finditer(r"\bcase\s+([^:;{}]+?)\s*:", self.plain[block:self.ends[block]])]
                    out.append((open_, "switch", self.text[open_ + 1:self.ends[open_]], labels, every))
        # An if without a block.
        start = self.before(at)
        self.head(start, at, out)
        return out

    def head(self, start, end, out):
        """The if that a block or a statement belongs to, and those before it whose else it is."""
        text = self.plain[start:end]
        m = re.search(r"\bif\s*\(", text)
        other = re.match(r"\s*else\b", text)
        if other:
            back = start - 1  # The end of the block before.
            while back >= 0 and self.plain[back] == "}" and back in self.starts:
                block = self.starts[back]
                begin = self.before(block)
                n = re.search(r"\bif\s*\(", self.plain[begin:block])
                if not n:
                    break
                open_ = begin + n.end() - 1
                if open_ in self.ends:
                    out.append((open_, "if", self.text[open_ + 1:self.ends[open_]], False))
                if not re.match(r"\s*else\b", self.plain[begin:block]):
                    break
                back = begin - 1
        if m:
            open_ = start + m.end() - 1
            if open_ in self.ends and self.ends[open_] < end:
                out.append((open_, "if", self.text[open_ + 1:self.ends[open_]], True))


class Wish:
    """What is wanted for one way to a place."""

    def __init__(self):
        self.quests, self.notes, self.held, self.lacking, self.worn, self.levels = {}, {}, {}, set(), [], {}
        self.who = self.thing = self.command = self.handler = None
        self.used, self.picks, self.at, self.inside = {}, [], {}, None


class Aim:
    def __init__(self, sources, ids):
        """`ids` has the numbers of names: ItemId, NpcId, SceneryId, BoundaryId, Quests."""
        self.sources, self.ids = sources, ids

    def value(self, source, text, env, depth=0):
        """A number and what kind of number it is, or None."""
        text = bare(text or "")
        if re.fullmatch(r"-?\d+", text):
            return int(text), None
        m = re.fullmatch(r"(?:\w+\.)*?(ItemId|NpcId|SceneryId|BoundaryId|Quests|Skill)\.(\w+)(?:\.id\(\))?", text)
        if m:
            of = {n: i for i, n in enumerate(SKILLS)} if m[1] == "Skill" else self.ids[m[1]]
            return (int(of[m[2]]), m[1]) if m[2] in of else None
        if depth < 4 and text in env:
            inner, source2, env2 = env[text]
            return self.value(source2, inner, env2, depth + 1)
        if depth < 4 and text.split(".")[-1] in source.numbers:
            return self.value(source, source.numbers[text.split(".")[-1]], {}, depth + 1)
        if text in self.ids["NpcId"]:  # A label of a switch over an enum.
            return int(self.ids["NpcId"][text]), "NpcId"
        if text in self.ids["ItemId"]:
            return int(self.ids["ItemId"][text]), "ItemId"
        return None

    def way(self, rng, f, at):
        """Frames from where an action begins to a place: (source, method's body, place, what its parameters are)."""
        frames, seen = [], set()
        for _ in range(12):
            source = self.sources[f]
            method = source.method(at)
            if not method:
                return None
            start, name, params, body = method
            frames.append((f, body, at, name, params))
            if re.match(r"(on|block)[A-Z]", name):
                return self.settle(frames[::-1])
            if (f, name) in seen:
                return None
            seen.add((f, name))
            sites = [(f, s) for s in source.sites(name) if not body < s < source.ends[body]]
            if not sites:
                sites = [(g, s) for g, other in enumerate(self.sources) if g != f and name in other.plain for m in [None] for s in self.outside(other, name)]
            # Only those that pass what a switch over a parameter wants.
            for _, kind, text, *more in source.conditions(body, at):
                wanted = more[0] if kind == "switch" else None
                if kind == "if" and more[0] and (m := re.fullmatch(r"\s*(\w+)\s*==\s*([\w.()]+)\s*", text)):
                    text, wanted = m[1], [m[2]]
                if wanted and text.strip() in params:
                    n = params.index(text.strip())
                    last = {w.split(".")[-1] for w in wanted if w}
                    fit = [(g, s) for g, s in sites if len(a := self.args(self.sources[g], s)) == len(params) and a[n].strip().split(".")[-1] in last]
                    sites = fit or sites
            if not sites:
                return None
            f, at = rng.choice(sites)
        return None

    def outside(self, source, name):
        return [m.start(1) for m in re.finditer(rf"\.({name})\s*\(", source.plain)]

    def args(self, source, site):
        open_ = source.plain.index("(", site)
        return split(source.text[open_ + 1:source.ends.get(open_, open_ + 1)], ",")

    def settle(self, frames):
        out, env = [], {}
        for i, (f, body, at, name, params) in enumerate(frames):
            source = self.sources[f]
            out.append((source, body, at, name, env))
            if i + 1 < len(frames):
                args = self.args(source, at)
                env = {p: (a, source, env) for p, a in zip(frames[i + 1][4], args)}
        return out

    def wish(self, rng, f, at):
        way = self.way(rng, f, at)
        if not way:
            return None
        w = Wish()
        w.handler = way[0][3]
        for source, body, place, _, env in way:
            for where, kind, text, *more in source.conditions(body, place):
                if kind == "if":
                    self.want(rng, w, source, where, text, more[0], env)
                else:
                    labels, every = more
                    label = rng.choice(labels)
                    if label is None:
                        # Something that none of the labels is.
                        taken = {v[0] for e in every if (v := self.value(source, e, env))}
                        free = [n for n in range(-1, 16) if n not in taken]
                        if free and re.search(r"getQuestStage|getInt|multi", self.what(source, where, text, env)[0]):
                            self.compare(rng, w, source, where, text, "==", str(rng.choice(free)), env)
                    else:
                        self.compare(rng, w, source, where, text, "==", label, env)
        return w

    def want(self, rng, w, source, where, text, yes, env, depth=0):
        """Sees to it that a condition holds, or does not."""
        text = bare(text)
        for by, all_ in (("||", not yes), ("&&", yes)):
            parts = split(text, by)
            if len(parts) > 1:
                for part in parts if all_ else [rng.choice(parts)]:
                    self.want(rng, w, source, where, part, yes, env, depth)
                return
        if text.startswith("!") and not text.startswith("!="):
            return self.want(rng, w, source, where, text[1:], not yes, env, depth)
        m = next(((split(text, op), op) for op in ("==", "!=", ">=", "<=", ">", "<") if len(split(text, op)) == 2), None)
        if m and "->" not in text:
            (left, right), op = m
            return self.compare(rng, w, source, where, left, op if yes else FLIP[op], right, env)
        self.fact(rng, w, source, where, text, yes, env, depth)

    def what(self, source, where, text, env, depth=0):
        """What a variable stands for."""
        text = bare(text)
        if depth < 4 and re.fullmatch(r"\w+", text):
            if text in env:
                inner, source2, env2 = env[text]
                return self.what(source2, len(source2.plain), inner, env2, depth + 1) if not re.fullmatch(r"\w+", inner.strip()) or inner.strip() in env2 else (inner.strip(), source2, env2)
            method = source.method(where)
            begin = method[3] if method else 0
            set_ = [m for m in re.finditer(rf"\b{text}\s*=(?!=)", source.plain[begin:where])]
            if set_:
                a = begin + set_[-1].end()
                end = source.plain.find(";", a)
                return self.what(source, a, source.text[a:end], env, depth + 1)
        return text, source, env

    def meet(self, rng, op, v, low=-1):
        """A number that a comparison holds for."""
        return {"==": v, ">=": v + rng.choice([0, 0, 1]), "<=": max(low, v - rng.choice([0, 0, 1])), ">": v + rng.choice([1, 1, 2]), "<": max(low, v - 1), "!=": v + 1 if rng.random() < .5 or v <= low else v - 1}[op]

    def compare(self, rng, w, source, where, left, op, right, env):
        v = self.value(source, right, env)
        if v is None:
            v = self.value(source, left, env)
            if v is None:
                return
            left, op = right, {">": "<", "<": ">", ">=": "<=", "<=": ">="}.get(op, op)
        v, kind = v
        name = bare(left)
        text, source2, env2 = self.what(source, where, left, env)
        item = lambda n=1: (self.value(source2, a.strip(), env2) or [None])[0] if (a := split(text[text.index("(") + 1:text.rindex(")")], ",")[n]) else None
        try:
            if "getQuestStage(" in text:
                q = self.quest_of(source2, text, env2)
                if q is not None:
                    w.quests[q] = self.meet(rng, op, v)
            elif re.match(r"(?:Functions\.)?multi\(", text):
                w.picks.append(max(0, self.meet(rng, op, v, 0)))
            elif m := re.search(r"getCache\(\)\.getInt\(\s*\"([^\"]+)\"", text):
                w.notes[m[1]] = str(self.meet(rng, op, v, 0))
            elif "countId(" in text:
                n = item(0)
                if n is not None:
                    many = max(0, self.meet(rng, op, v, 0))
                    w.held[n] = max(many, w.held.get(n, 0))
                    if not many:
                        w.lacking.add(n)
            elif re.search(r"getLevel\(|getCurrentLevel\(|getMaxLevel\(|getMaxStat\(", text):
                m = re.search(r"Skill\.(\w+)", text)
                if m and m[1] in SKILLS:
                    w.levels[SKILLS.index(m[1])] = min(99, max(1, self.meet(rng, op, v, 1)))
            elif m := re.search(r"\.get([XY])\(\)$", text):
                if op != "!=":
                    owner = "thing" if re.match(r"(obj|object|gameObject|command)\b|.*getLocation", text) and not text.startswith("player") else "player"
                    if not re.match(r"(n|npc)\.", text):
                        w.at[owner, m[1]] = self.meet(rng, op, v, 0)
            elif re.search(r"getCatalogId\(\)|getItemId\(\)", text) or kind == "ItemId":
                if op == "==":
                    w.used[re.match(r"\w*", text)[0]] = v
            elif re.search(r"\.getID\(\)|getById\(", text) or kind in ("NpcId", "SceneryId", "BoundaryId"):
                if op == "==":
                    person = kind == "NpcId" or kind is None and re.match(r"(n|npc|\w*[nN]pc\w*|target|affectedmob)\b", text.split("(")[-1] if "getById" in text else text)
                    if person:
                        w.who = v
                    else:
                        w.thing = v
        except (ValueError, IndexError):
            pass

    def quest_of(self, source, text, env):
        m = re.search(r"Quests\.(\w+)", text)
        name = m[1] if m else source.quest
        return int(self.ids["Quests"][name]) if name in self.ids["Quests"] else None

    def fact(self, rng, w, source, where, text, yes, env, depth):
        """A condition that is a call, or a name for one."""
        whole, source2, env2 = self.what(source, where, text, env)
        if whole != text and depth < 4:
            return self.want(rng, w, source2, where if source2 is source else len(source2.plain), whole, yes, env2, depth + 1)
        inner = text[text.index("(") + 1:text.rindex(")")] if "(" in text and ")" in text else ""
        args = split(inner, ",")
        if m := re.search(r"getCache\(\)\.(hasKey|getBoolean)\(\s*\"([^\"]+)\"", text):
            if m[1] == "getBoolean":
                w.notes[m[2]] = "true" if yes else "false"
            elif not yes:
                w.notes[m[2]] = "-"
            else:
                w.notes.setdefault(m[2], "?")
        elif m := re.search(r"(hasCatalogID|ifheld|hasEquipped|isWearing)\((.*)", text, re.S):
            args = split(m[2][:m[2].rfind(")")] if m[2].count(")") > m[2].count("(") else m[2], ",")
            args = args[1:] if m[1] == "ifheld" else args
            v = self.value(source, args[0], env) if args else None
            if v:
                if m[1] == "hasEquipped":
                    w.worn += [v[0]] if yes else []
                elif yes:
                    n = self.value(source, args[1], env) if m[1] == "ifheld" and len(args) > 1 else None
                    w.held[v[0]] = max(n[0] if n else 1, w.held.get(v[0], 0))
                else:
                    w.lacking.add(v[0])
        elif "compareItemsIds(" in text:
            if yes and len(args) == 4:
                a, b = (self.value(source, x, env) for x in args[2:])
                if a and b:
                    w.used["item1"], w.used["item2"] = a[0], b[0]
        elif "inArray(" in text and yes:
            args = split(text[text.index("inArray(") + 8:text.rindex(")")], ",")
            who = next((a.strip() for a in args if re.search(r"\.get\w+\(\)\s*$", a)), None)
            rest = [a for a in args if a.strip() != who]
            many = []
            for a in rest:
                a = a.strip()
                if a.split(".")[-1] in source.lists:
                    many += split(source.lists[a.split(".")[-1]], ",")
                elif m := re.search(r"\{([^{}]*)\}", a, re.S):
                    many += split(m[1], ",")
                else:
                    many.append(a)
            many = [a.strip() for a in many if a.strip()]
            if who and many:
                self.compare(rng, w, source, where, who, "==", rng.choice(many), env)
        elif m := re.search(r"inBounds\(\s*(\d+),\s*(\d+),\s*(\d+),\s*(\d+)\s*\)", text):
            if yes and "player" in text:
                a, b, c, d = map(int, m.groups())
                w.inside = (rng.randint(min(a, c), max(a, c)), rng.randint(min(b, d), max(b, d)))
        elif m := re.search(r"command\w*(?:\.\w+\(\))*\.equals(?:IgnoreCase)?\(\s*\"([^\"]*)\"", text):
            if yes:
                w.command = m[1].lower()
        elif (m := re.match(r"(?:this\.)?(\w+)\(", text)) and depth < 3:
            # A method of the same file that only returns something.
            for start, name, params, body in source.methods:
                back = re.fullmatch(r"\s*return\s+(.*?);\s*", source.text[body + 1:source.ends[body]], re.S) if name == m[1] else None
                if back and len(params) == len(args):
                    return self.want(rng, w, source, body, back[1], yes, {p: (a, source, env) for p, a in zip(params, args)}, depth + 1)
