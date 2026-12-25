"""Looks for things that the translation lost: audit.py

Counts the texts and the calls in what is left of each class of the original (target/translate/src, with the dead
branches gone) and in the Rust made from it, and names each text or method that the Rust has fewer of. What the port does
without on purpose is listed below. Run it after tools/translate/install.sh.
"""
import collections, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TEXT = re.compile(r'"((?:[^"\\\n]|\\.)*)"')
# Statements that only write a log.
LOG = re.compile(r"(?:LOGGER|LogManager|getGameLogger\(\)|System\.(?:out|err))\b|\.(?:printStackTrace|submitSqlLogging)\(|\bnew GenericLog\b")
# Classes that are only a list of names here.
LISTS = {"constants.Skills", "plugins.shared.constants.Quests"}
flat = lambda name: name.replace("_", "").lower()


def without_logs(java):
    """The source without the statements that only write a log."""
    out, at = [], 0
    for m in LOG.finditer(java):
        if m.start() < at:
            continue
        start = max(java.rfind(c, at, m.start()) for c in ";{}") + 1 or at
        depth, i, quoted = 0, m.start(), False
        while i < len(java):
            c = java[i]
            if quoted:
                i += c == "\\"
                quoted = c != '"'
            elif c == '"':
                quoted = True
            elif c in "({":
                depth += 1
            elif c in ")}":
                depth -= 1
            elif c == ";" and depth <= 0:
                break
            i += 1
        out.append(java[at:start])
        at = i
    return "".join(out) + java[at:]


rust = {}
for crate in ("rsc-server", "rsc-content"):
    base = ROOT / "crates" / crate / "src/port"
    for f in base.rglob("*.rs"):
        rust[flat(f.relative_to(base).with_suffix("").as_posix().replace("/", "."))] = f

lost = collections.Counter()
missing = []
for f in sorted((ROOT / "target/translate/src").glob("*.java")):
    key = flat(f.stem.removeprefix("plugins.authentic.").removeprefix("plugins.shared.").replace("impl.", "impl."))
    to = rust.get(key) or rust.get(key.replace(".impl.", ".impl"))
    if to is None:
        missing.append(f.stem)
        continue
    java, port = without_logs(f.read_text(encoding="utf-8")), to.read_text(encoding="utf-8")
    want = collections.Counter(TEXT.findall(java))
    have = collections.Counter(TEXT.findall(port))
    everything = "\n".join(have)
    for text, n in want.items():
        # Several texts that are always put together have become one.
        if have[text] < n and text and not (have[text] == 0 and text in everything and len(text) > 8) and f.stem not in LISTS:
            print(f"{f.stem}: text {n} -> {have[text]}: {text[:100]}")
            lost["texts"] += 1
    bare = TEXT.sub('""', java)
    calls = collections.Counter(flat(m) for m in re.findall(r"(?:\.|\b)([a-z]\w*)\s*\((?=[^;]*)", bare) if m not in ("if", "for", "while", "switch", "catch", "synchronized", "return", "super", "this"))
    made = TEXT.sub('""', port)
    names = collections.Counter(flat(m) for m in re.findall(r"([a-z_][a-z0-9_]*)(?:::<[^(]*>|<'a[^(]*>)?\(", made))
    for call, n in calls.items():
        if call in ("nextint", "tostring", "size", "aslist", "valueof", "getclass", "arraycopy", "add"):
            continue  # these have other names in Rust
        got = sum(k for name, k in names.items() if name == call or name.startswith(call))
        if got < n:
            print(f"{f.stem}: call {n} -> {got}: {call}")
            lost["calls"] += 1
print(dict(lost), "no Rust for:", missing)
