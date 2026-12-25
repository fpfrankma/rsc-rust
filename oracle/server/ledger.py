"""Says how much of the port the comparisons with the original ran: ledger.py <coverage in lcov form> [folder]

Writes LEDGER.md, and target/cover/never.txt with every function that never ran. With a folder, for a run that compares
nothing, it writes only a never.txt there.
"""
import collections, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
functions, lines = collections.defaultdict(dict), collections.defaultdict(dict)  # file -> line -> how often it ran
file, at = None, {}
for row in open(sys.argv[1], encoding="utf-8"):
    kind, _, rest = row.strip().partition(":")
    if kind == "SF":
        path = pathlib.PureWindowsPath(rest)
        file = path.relative_to(ROOT).as_posix() if "port" in path.parts and path.is_relative_to(ROOT) else None
        at = {}
    elif file is None:
        continue
    elif kind == "FN":
        line, name = rest.split(",", 1)
        at[name] = int(line)
    elif kind == "FNDA":
        count, name = rest.split(",", 1)
        functions[file][at[name]] = max(functions[file].get(at[name], 0), int(count))
    elif kind == "DA":
        line, count = rest.split(",")[:2]
        lines[file][int(line)] = max(lines[file].get(int(line), 0), int(count))

groups = collections.defaultdict(lambda: [0, 0, 0, 0])
rows, never = [], []
for file in sorted(lines):
    source = (ROOT / file).read_text(encoding="utf-8").splitlines()
    named = {}
    for line, count in functions[file].items():
        found = re.match(r"\s*(?:pub(?:\([a-z]+\))? )?(?:async )?(?:extern \"C\" )?fn (\w+)", source[line - 1])
        if found:  # The rest is closures and what waits inside a function.
            named[line] = (found[1], count)
    ran = sum(count > 0 for _, count in named.values())
    hit = sum(count > 0 for count in lines[file].values())
    never += [f"{file}:{line} {name}" for line, (name, count) in sorted(named.items()) if not count]
    crate, area = file.split("/")[1], "/".join(file.split("/")[4:-1]) or "."
    for group in ((crate, "all"), (crate, area)):
        for i, n in enumerate((len(named), ran, len(lines[file]), hit)):
            groups[group][i] += n
    if crate == "rsc-content":
        rows.append((file.split("/port/")[1].removesuffix(".rs"), len(named), ran, len(lines[file]), hit))


def row(name, functions, ran, lines, hit):
    return f"| {name} | {ran} of {functions} | {hit} of {lines} | {100 * hit // max(lines, 1)}% |"


HEAD = "|---|---|---|---|"
out = ["# What the comparisons reach", "",
       "Written by `oracle/server/cover.sh`; do not edit. It plays every script of `oracle/server/diff.sh` and notes which",
       "translated code runs. What ran in a script whose output is the same as the original's is right at least there.",
       "What never ran is only known to compile. The functions that never ran are in `target/cover/never.txt`.", "",
       "| Part | Functions | Lines | |", HEAD]
out += [row("**" + crate + "**" if area == "all" else f"{crate} {area}", *n) for (crate, area), n in sorted(groups.items(), key=lambda g: (g[0][0], g[0][1] != "all", g[0][1]))]
out += ["", "## Each script", "", "| Script | Functions | Lines | |", HEAD] + [row(*r) for r in rows]
to = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "target/cover"
if len(sys.argv) < 3:
    (ROOT / "LEDGER.md").write_text("\n".join(out) + "\n", encoding="utf-8")
(to / "lines.md").write_text("\n".join(out) + "\n", encoding="utf-8")
(to / "never.txt").write_text("\n".join(never) + "\n", encoding="utf-8")
for crate in ("rsc-content", "rsc-server"):
    print(row(crate, *groups[crate, "all"]))
