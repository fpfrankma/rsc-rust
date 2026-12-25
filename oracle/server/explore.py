"""Looks for situations that run code nothing ran before: explore.py <minutes> [free]

Tries random ones in many worlds at once. Each is made from what the original's script speaks of just before a line that
nothing has reached, by what cover.sh and earlier runs of this wrote down, or of what has to hold for that line (aim.py). The rounds are kept that ran something new or
that went wrong in a new way. They become scripts for diff.sh, in
target/oracle/scenes/found-<number>.txt (or freefound-...), after those that are there already. A later run begins with
the rounds that earlier ones kept. target/explore/never.txt says which functions still have not run.
"""
import hashlib, json, os, pathlib, random, re, shutil, subprocess, sys, threading, time
import aim, scenes
from scenes import BOUNDARIES, DEFS, ITEM, NPC, NPCS, OUT, ROOT, SCENERY, SERVER, STRONG, TRADES, names, short

WINDOWS = sys.platform == "win32"
# At a low priority, so that the computer stays usable.
LOW = subprocess.BELOW_NORMAL_PRIORITY_CLASS if WINDOWS else 0
NICE = [] if WINDOWS else ["nice", "-n", "8"]
WORKERS = int(os.environ.get("JOBS", 3))
PLAYERS = 14
ROUNDS = 14  # In a script.
FREE = "free" in sys.argv[2:]
KIND = "freefound" if FREE else "found"

QUEST = dict(re.findall(r"int (\w+) = (\d+);", (SERVER / "src/com/openrsc/server/constants/Quests.java").read_text(encoding="utf-8")))
PLUGINS = SERVER / "plugins/com/openrsc/server/plugins"
FILES = [f for part in ("authentic", "shared") for f in sorted((PLUGINS / part).rglob("*.java")) if "commands" not in f.parts]
FILES += [f for f in sorted((SERVER / "src/com/openrsc/server/net/rsc/handlers").glob("*.java"))]
TEXTS = [re.sub(r"^import .*$", "", f.read_text(encoding="utf-8"), flags=re.M) for f in FILES]
EVERYTHING = "\n".join(TEXTS)
KEYS = {}  # What scripts remember about players, and as what.
for how, key in re.findall(r"getCache\(\)\.(get\w+|store|set|put|hasKey|remove)\(\s*\"([^\"\s]+)\"", EVERYTHING):
    KEYS.setdefault(key, set()).add(how)
# Not those that only OpenRSC's own additions store: nobody here can have them.
STORED = set(re.findall(r"\.(?:store|set|put)\(\s*\"([^\"\s]+)\"", EVERYTHING + "".join(f.read_text(encoding="utf-8") for f in (SERVER / "src").rglob("*.java"))))
CUSTOM = "".join(f.read_text(encoding="utf-8") for part in ("custom", "retro") for f in (PLUGINS / part).rglob("*.java"))
KEYS = {key: how for key, how in KEYS.items() if key in STORED or f'"{key}"' not in CUSTOM and not key.endswith("_voucher") and key not in ("mice_to_meet_you", "ester_rings", "pumpkin_pies_given")}
# What is kept as text: recipes and catches, as numbers with lines between them.
RECIPES = [re.findall(r"\"(\d+(?:-\d+)+!?)\"", t) for t in TEXTS]


def words_of(rng, f):
    """A text that a script could have kept, perhaps one that is not finished."""
    if RECIPES[f] and rng.random() < .8:
        parts = rng.choice(RECIPES[f]).split("-")
        return "-".join(parts[:rng.randrange(2, len(parts) + 1)] if rng.random() < .5 else parts)
    return "-".join(str(i) for i in rng.sample(WHOLE[f].items or [349, 351], min(2, len(WHOLE[f].items) or 2)))


ALL_ITEMS, ALL_THINGS = [i for i in ITEM.values() if 0 <= i < 1290], sorted(SCENERY)
GROUND = {}  # Where things lie, by id.
for lies in json.loads((DEFS / "locs/GroundItems.json").read_text(encoding="utf-8"))["grounditems"]:
    GROUND.setdefault(lies["id"], []).append((lies["pos"]["X"], lies["pos"]["Y"]))
SCENERY_ID, BOUNDARY_ID = names("SceneryId"), names("BoundaryId")


CANNON = [ITEM[n] for n in ("DWARF_CANNON_BASE", "DWARF_CANNON_STAND", "DWARF_CANNON_BARRELS", "DWARF_CANNON_FURNACE", "MULTI_CANNON_BALL")]


class Piece:
    """What a part of a script speaks of."""

    def __init__(self, text):
        ids = lambda enum, of: [of[n] for n in dict.fromkeys(re.findall(enum + r"\.([A-Z_0-9]+)", text)) if 0 <= of.get(n, -1) < 1290]
        self.items = ids("ItemId", ITEM)
        self.people = [n for n in ids("NpcId", NPC) if n in NPCS]
        self.lying = [i for i in self.items if i in GROUND]
        self.numbers = list(dict.fromkeys(int(n) for n in re.findall(r"(?<![\w.])\d{1,4}\b", text)))
        known = set(self.numbers)
        self.items += [n for n in self.numbers if 20 < n < 1290 and re.search(rf"(?i)(item|id)\w*[^\n]{{0,30}}\b{n}\b", text)][:20]
        self.quests = [int(QUEST[n]) for n in dict.fromkeys(re.findall(r"Quests\.([A-Z_]+)", text)) if n in QUEST and int(QUEST[n]) < 50]
        self.keys = list(dict.fromkeys(k for k in re.findall(r"\"([^\"\s]+)\"", text) if k in KEYS))
        self.stages = [n for n in self.numbers if n < 20] + [-1, 0]
        named = lambda enum, of: [of[n] for n in re.findall(enum + r"\.([A-Z_0-9]+)", text) if n in of]
        self.things = [(x, y) for n in self.numbers + named("SceneryId", SCENERY_ID) if n in SCENERY for x, y, _ in self.best(SCENERY[n], known)]
        self.walls = [w for n in self.numbers + named("BoundaryId", BOUNDARY_ID) if n in BOUNDARIES for w in self.best(BOUNDARIES[n], known)]
        self.places = [(x, y) for x, y in re.findall(r"\b(\d{1,3}),\s*(\d{2,4})\b", text) if 40 < int(x) < 900 and 40 < int(y) < 3700]

    @staticmethod
    def best(places, known):
        """Those that the script names the coordinates of, or a few."""
        return ([p for p in places if p[0] in known and p[1] in known] or [p for p in places if p[0] in known or p[1] in known] or places)[:6]


WHOLE = [Piece(t) for t in TEXTS]
plain = lambda name: name.lower().replace("_", "")
SOURCE = {plain(f.relative_to(PLUGINS / "authentic" if (PLUGINS / "authentic") in f.parents else PLUGINS if PLUGINS in f.parents else SERVER / "src/com/openrsc/server").with_suffix("").as_posix()): i for i, f in enumerate(FILES)}


def unreached():
    """Where nothing has been, as pairs of a file and a place in its text, one for each line of the port that never ran."""
    ran = {}
    for lcov in (ROOT / "target/cover/all.lcov", *sorted(TARGET.glob("*.lcov"))):
        file = None
        for row in open(lcov, encoding="utf-8") if lcov.exists() else []:
            if row.startswith("SF:"):
                path = pathlib.PureWindowsPath(row[3:].strip()).as_posix()
                # Another computer may have written it, so only the part within the project counts.
                path = (ROOT / path[path.find("crates/"):]).as_posix()
                file = ran.setdefault(path, {}) if "/src/port/" in path else None
            elif row.startswith("DA:") and file is not None:
                line, count = row[3:].split(",")[:2]
                file[int(line)] = file.get(int(line), 0) + int(count)
    places = []
    for path, lines in ran.items():
        f = SOURCE.get(plain(path.split("/src/port/")[1].removesuffix(".rs")))
        if f is None or FREE and "/members/" in path:
            continue
        source = pathlib.Path(path).read_text(encoding="utf-8").splitlines()
        starts = [i for i, line in enumerate(source, 1) if re.match(r"\s*(pub )?fn \w+", line)] + [len(source) + 1]
        for first, end in zip(starts, starts[1:]):
            missed = [line for line in range(first, end) if lines.get(line) == 0]
            name = plain(re.search(r"fn (\w+)", source[first - 1])[1])
            if not missed or name in ("ismembers", "getquestid", "getquestname", "new", "init"):
                continue
            # The method of that name, or the one whose name it starts with, if there are several.
            methods = [(m.start(), plain(m[1])) for m in re.finditer(r"(?:public|private|protected|static|void|int|boolean)[^;=(){}\n]*?\b(\w+)\s*\([^;{}]*\{", TEXTS[f])]
            found = [i for i, (_, m) in enumerate(methods) if m == name] or [i for i, (_, m) in enumerate(methods) if name.startswith(m)]
            if found:
                at = methods[found[0]][0]
                to = methods[found[0] + 1][0] if found[0] + 1 < len(methods) else len(TEXTS[f])
                places += [(f, at + (to - at) * (line - first) // (end - first)) for line in missed]
    return places


def trade(rng, skill):
    """Somebody at work, with tools and materials."""
    tools, materials, places = TRADES[skill]
    ready = ["clear {s}", f"auto {{s}} {rng.randrange(1, 1 << 30)}"]
    held = [rng.choice(tools)] + rng.sample(tools, rng.randrange(min(3, len(tools)))) + rng.sample(materials, rng.randrange(1, min(5, len(materials) + 1)))
    held = list(dict.fromkeys(held))
    many = rng.choice([1, 2, 5, 40])
    ready += [f"give {{s}} {item} {1 if item in tools and rng.random() < .8 else many}" for item in held]
    if rng.random() < .25:
        ready.append(f"current {{s}} {rng.randrange(6, 18)} {rng.choice([1, 5, 20, 40, 60])}")
    if rng.random() < .05:
        ready.append("tired {s} 75000")
    if rng.random() < .1:
        ready.append(f"send {{s}} 169 {short(rng.randrange(len(held)))}")
    place = rng.choice(places)
    x, y, _ = rng.choice(SCENERY.get(place) or [(125, 640, 0)])
    if place not in SCENERY:
        ready.append(f"thing {{s}} {place} {x} {y} 0 0")
    ready.append(f"stand {{s}} {x} {y}" if rng.random() < .7 else f"tele {{s}} {rng.choice(['120 648', '216 640', '426 432'])}")
    # Things of which one can have many take one place, others one each, so where the materials are is not certain.
    slot = lambda: short(rng.choice([0, rng.randrange(len(held)), rng.randrange(len(held)), rng.randrange(12)]))
    acts = []
    for _ in range(rng.choice([1, 2, 3])):
        acts.append(rng.choice([[f"send {{s}} 115 {short(x, y)}{slot()}"]] * 3 + [[f"send {{s}} 136 {short(x, y)}"]] * 2 + [[f"send {{s}} 79 {short(x, y)}"]] + [[f"send {{s}} 91 {slot()}{slot()}"]] * 4 + [[f"send {{s}} 90 {slot()}"]]
            + [[f"send {{s}} 246 {short(1)}", "tick 2", f"send {{s}} 53 {short(120, 648, held[-1])}{short(0)}"]]))
    return ready, acts, rng.choice([10, 25, 25, 45])


def cannon(rng):
    """The dwarves' cannon is built, fed, fired and taken away, or something of that goes wrong."""
    x, y = rng.choice([(120, 640), (110, 670), (270, 420), (650, 750), (120, 300)])
    x += rng.randrange(8)
    ready = ["clear {s}", f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"quest {{s}} {QUEST['DWARF_CANNON']} {rng.choice([-1, -1, -1, 5])}"]
    ready += [line for item in CANNON for line in ([f"give {{s}} {item} {rng.choice([1, 10, 100]) if item == CANNON[-1] else 1}"] if rng.random() < .97 else [])] + [f"tele {{s}} {x} {y}"]
    acts = [["send {s} 90 0000"]] + [[f"send {{s}} 115 {short(x, y, 0)}"] for _ in range(rng.choice([4, 4, 4, 2, 1]))]
    acts += rng.choice([[[f"send {{s}} 136 {short(x, y)}"]] * 2 + [[f"send {{s}} 79 {short(x, y)}"]], [[f"send {{s}} 79 {short(x, y)}"]], [[f"send {{s}} 136 {short(x, y)}"], ["tele {s} 120 648"]]])
    return ready, acts, 12


AIM = aim.Aim([aim.Source(t) for t in TEXTS], {"ItemId": ITEM, "NpcId": NPC, "SceneryId": SCENERY_ID, "BoundaryId": BOUNDARY_ID, "Quests": QUEST})


def aimed(rng, f, at):
    """What the conditions around a place ask for, or None."""
    w = AIM.wish(rng, f, at)
    if not w or w.handler.startswith("block") and not re.match(r"block(Talk|Op|Use|Kill|Attack|Take|Drop)", w.handler):
        return None
    does, whole = re.sub(r"^(on|block)", "", w.handler), WHOLE[f]
    ready = ["clear {s}", f"auto {{s}} {rng.randrange(1, 1 << 30)}"]
    # Now and then a menu goes another way.
    picks = [p if rng.random() < .95 else rng.randrange(5) for p in w.picks]
    if picks:
        ready.append("pick {s} " + " ".join(map(str, picks)))
    for quest in {**dict.fromkeys(whole.quests), **w.quests}:
        stage = w.quests.get(quest)
        ready.append(f"quest {{s}} {quest} {rng.choice(whole.stages) if stage is None else stage}")
    for key in dict.fromkeys([*whole.keys, *w.notes]):
        value = w.notes.get(key, "-")
        if value == "?":
            how = KEYS.get(key, set())
            value = words_of(rng, f) if "getString" in how else str(rng.choice([1, 1, 2, 3])) if how & {"getInt", "set"} else rng.choice(["0L", "1767614400000L"]) if "getLong" in how else "true"
        elif key not in w.notes and key in KEYS and rng.random() < .12:
            value = words_of(rng, f) if "getString" in KEYS[key] else "true" if not KEYS[key] & {"getInt", "set", "getLong"} else "1" if "getLong" not in KEYS[key] else "0L"
        if key in KEYS:
            ready.append(f"note {{s}} {key} {value}")
    ready += [f"current {{s}} {skill} {w.levels.get(skill, 99)}" for skill in ([*w.levels] if rng.random() < .8 else range(18))]
    slots = []
    def give(item, n=1):
        if 0 <= item < 1290 and len(slots) < 26:
            slots.append(item)
            ready.append(f"give {{s}} {item} {n}")
    used = [*w.used.values()]
    for item in used:
        give(item, w.held.get(item, 1))
    if not used and does in ("UseNpc", "UseLoc", "UseInv", "UseBound", "UseObj", "OpInv", "DropObj", "InvUseOnWallObject", "UsePlayer") and whole.items:
        give(rng.choice(whole.items))
    if len(used) < 2 and does == "UseInv" and whole.items:
        give(rng.choice(whole.items))
    for item in w.worn:
        if item not in slots:
            give(item)
        ready.append(f"send {{s}} 169 {short(slots.index(item)) if item in slots else short(0)}")
    for item, n in w.held.items():
        if item not in used and n:
            # What doesn't stack takes a place each.
            for _ in range(n if n < 8 else 1):
                give(item, 1 if n < 8 else n)
    if rng.random() < .4:
        for item in rng.sample(whole.items, min(len(whole.items), rng.choice([1, 2, 4]))):
            if item not in w.lacking and item not in slots:
                give(item)
    acts, near = [], None
    if does in ("TalkNpc", "UseNpc", "KillNpc", "AttackNpc", "SpellNpc", "PlayerRangeNpc", "EscapeNpc", "OpNpc"):
        who = w.who if w.who is not None else rng.choice(whole.people) if whole.people else None
        if who is None:
            return None
        x, y, _ = rng.choice(NPCS[who]) if who in NPCS else (None, None, 0)
        place = w.inside or (w.at.get(("player", "X"), x), w.at.get(("player", "Y"), y)) if any(owner == "player" for owner, _ in w.at) or w.inside else None
        if place and None in place:
            place = None
        if who in NPCS:
            ready.append(f"visit {{s}} {who} {rng.randrange(9)}")
        elif not place:
            x, y = rng.choice([(int(x), int(y)) for x, y in whole.places] or [(120, 648)])
            ready.append(f"tele {{s}} {x} {y}")
        if place:
            ready.append(f"tele {{s}} {place[0]} {place[1]}")
        if who not in NPCS or place:
            ready.append(f"meet {{s}} {who}")
        if does == "SpellNpc":
            ready += [f"give {{s}} {rune} 200" for rune in (31, 32, 33, 34, 35, 36, 38, 40, 41, 42, 46, 619, 825)]
        if does == "PlayerRangeNpc":
            slot = len(slots)
            ready += ["give {s} 188 1", "give {s} 11 200", f"send {{s}} 169 {short(slot)}"]
        act = {"TalkNpc": [f"npc {{s}} 153 {who}"], "UseNpc": [f"npc {{s}} 135 {who} {short(0)}"], "OpNpc": [f"npc {{s}} 202 {who}"],
            "KillNpc": [f"weak {{s}} {who}", f"npc {{s}} 190 {who}"], "SpellNpc": [f"npc {{s}} 50 {who} {short(rng.randrange(48))}"]}.get(does, [f"npc {{s}} 190 {who}"])
        acts.append(act)
        if does == "KillNpc" or does == "UseNpc" and rng.random() < .3:
            acts += [act] * (1 if does == "KillNpc" else rng.choice([1, 3, 6]))
        if does == "EscapeNpc":
            acts.append([f"send {{s}} 187 {short(120, 648)}"])
        wait = 25 if len(acts) > 3 else 90 if len(picks) > 3 else 45
    elif does in ("OpLoc", "UseLoc", "ObjectAction", "SpellLoc"):
        thing = w.thing if w.thing is not None else rng.choice([i for i in (n for n in whole.numbers) if i in SCENERY] or [None])
        if thing is None:
            return None
        spots = [(x, y) for x, y, _ in SCENERY.get(thing, [])]
        want = [p for p in spots if all(w.at.get(("thing", c), p[i]) == p[i] for i, c in enumerate("XY"))]
        near = [p for p in want or spots if all(abs(w.at.get(("player", c), p[i]) - p[i]) < 9 for i, c in enumerate("XY"))]
        x, y = rng.choice(near or want or spots or [(w.at.get(("thing", "X"), 125), w.at.get(("thing", "Y"), 640))])
        if thing not in SCENERY:
            # A cannon has to be somebody's, see cannon().
            if not 0 < thing < 1189 or thing in (943, 946, 947, 948):
                return None
            ready.append(f"thing {{s}} {thing} {x} {y} 0 0")
        if any(owner == "player" for owner, _ in w.at) or w.inside:
            a, b = w.inside or (w.at.get(("player", "X"), x + rng.randrange(-1, 2)), w.at.get(("player", "Y"), y + rng.randrange(-1, 2)))
            ready.append(f"tele {{s}} {a} {b}")
        else:
            ready.append(f"stand {{s}} {x} {y}")
        wait = rng.choice([14, 25, 45])
        if does == "UseLoc":
            acts.append([f"send {{s}} 115 {short(x, y, 0)}"])
        elif does == "SpellLoc":
            ready += [f"give {{s}} {rune} 200" for rune in (31, 32, 33, 34, 35, 36, 38, 40, 41, 42, 46, 619, 825)]
            acts.append([f"send {{s}} 99 {short(x, y, rng.randrange(48))}"])
        else:
            acts.append([f"send {{s}} {rng.choice([136, 136, 79])} {short(x, y)}"])
    elif does in ("OpBound", "UseBound", "WallObjectAction", "InvUseOnWallObject"):
        wall = w.thing if w.thing is not None else rng.choice([n for n in whole.numbers if n in BOUNDARIES] or [None])
        if wall not in BOUNDARIES:
            return None
        spots = BOUNDARIES[wall]
        want = [p for p in spots if all(w.at.get(("thing", c), p[i]) == p[i] for i, c in enumerate("XY"))] or spots
        near = [p for p in want if all(abs(w.at.get(("player", c), p[i]) - p[i]) < 4 for i, c in enumerate("XY"))] or want
        x, y, side = rng.choice(near)
        dx, dy = rng.choice([(0, 0), (-1, 0) if side == 1 else (0, -1), (1, 0) if side == 1 else (0, 1)])
        ready.append(f"tele {{s}} {w.at.get(('player', 'X'), x + dx)} {w.at.get(('player', 'Y'), y + dy)}")
        wait = rng.choice([10, 25, 45])
        acts.append([f"send {{s}} 161 {short(x, y)}{side:02x}{short(0)}"] if "Use" in does else [f"send {{s}} {rng.choice([14, 127])} {short(x, y)}{side:02x}"])
    elif does in ("OpInv", "UseInv", "DropObj", "TakeObj", "UseObj", "WearObj", "RemoveObj", "SpellInv"):
        x, y = w.inside or (w.at.get(("player", "X")), w.at.get(("player", "Y")))
        item = used[0] if used else slots[0] if slots else None
        lies = GROUND.get(item, []) if does in ("TakeObj", "UseObj") else []
        if None in (x, y):
            x, y = rng.choice(lies or [(int(a), int(b)) for a, b in whole.places] or [(216, 640)]) if rng.random() < .7 else (120, 648)
        ready.append(f"tele {{s}} {x} {y}")
        wait = rng.choice([14, 25, 45])
        if item is None:
            return None
        if does in ("TakeObj", "UseObj"):
            # Its own, unless some lies there.
            if not lies:
                acts.append([f"send {{s}} 246 {short(0)}"])
            acts.append([f"send {{s}} 247 {short(x, y, item)}"] if does == "TakeObj" else [f"send {{s}} 53 {short(x, y, item)}{short(0 if lies else 1)}"])
        else:
            acts.append({"OpInv": [f"send {{s}} 90 {short(0)}"], "UseInv": [f"send {{s}} 91 {short(*rng.choice([(0, 1), (0, 1), (1, 0)]))}"], "DropObj": [f"send {{s}} 246 {short(0)}"], "WearObj": [f"send {{s}} 169 {short(0)}"],
                "RemoveObj": [f"send {{s}} 169 {short(0)}", "tick", f"send {{s}} 170 {short(0)}"], "SpellInv": [f"send {{s}} 4 {short(0, rng.randrange(48))}"]}[does])
    else:
        return None
    return ready, acts, wait


def job(rng, f, at):
    """Lines that set a situation up, then rounds of lines that do something in it."""
    if rng.random() < .7 and (found := aimed(rng, f, at)):
        return found
    skill = FILES[f].parent.name
    if skill in TRADES and rng.random() < .75:
        return trade(rng, skill)
    if "Cannon" in FILES[f].name and rng.random() < .3:
        return cannon(rng)
    text, whole = TEXTS[f], WHOLE[f]
    size = rng.choice([400, 1200, 4000])
    start = max(0, at - size * 3 // 4)
    piece = Piece(text[start:start + size])
    of = lambda kind, other=(): getattr(piece, kind) if getattr(piece, kind) and rng.random() < .85 else getattr(whole, kind) or list(other)
    pick = lambda kind, other=(): (lambda all: rng.choice(all) if all else None)(of(kind, other))

    ready = ["clear {s}", f"auto {{s}} {rng.randrange(1, 1 << 30)}"]
    for quest in whole.quests:
        ready.append(f"quest {{s}} {quest} {pick('stages') if rng.random() < .95 else -1}")
    for key in whole.keys:
        how = KEYS[key]
        if rng.random() < (.5 if key in piece.keys else .15):
            if "getBoolean" in how:
                value = rng.choice(["true", "true", "false"])
            elif "getLong" in how:
                value = rng.choice(["0L", "1767614400000L"])
            elif "getString" in how:
                value = words_of(rng, f)
            elif "getInt" in how or "set" in how:
                value = str(rng.choice([0, 1, 1, 2, 3, 5, 10] + piece.stages))
            else:
                value = "true"
        else:
            value = "-"
        ready.append(f"note {{s}} {key} {value}")
    if rng.random() < .2:
        ready.append(f"current {{s}} {rng.randrange(18)} {rng.choice([1, 5, 20, 40, 60])}")
    if rng.random() < .05:
        ready.append("tired {s} 75000")
    held = []
    if rng.random() < .9:
        for _ in range(rng.choice([1, 2, 2, 3, 4, 6, 10])):
            item = pick("items", ALL_ITEMS) if rng.random() < .97 else rng.choice(ALL_ITEMS)
            if item not in held:
                held.append(item)
                ready.append(f"give {{s}} {item} {rng.choice([1, 1, 1, 2, 5]) if len(held) > 2 or rng.random() < .8 else 100}")
    if rng.random() < .35:
        ready.append(f"give {{s}} 10 {rng.choice([1, 50, 5000])}")
    if rng.random() < .15:
        ready.append(f"send {{s}} 169 {short(rng.randrange(max(1, len(held))))}")
    elif rng.random() < .15:
        ready += [f"send {{s}} 169 {short(n)}" for n in range(12)]
    if rng.random() < .04:
        ready.append("current {s} 3 1")
    slot = lambda: short(rng.choice(range(max(1, len(held)))) if rng.random() < .8 else rng.randrange(8))

    acts, wait = [], 6
    person, thing, wall = pick("people"), pick("things"), pick("walls")
    lying = pick("lying")
    if rng.random() < .12:
        # With a bow, or runes for any spell.
        shoot = rng.random() < .5
        arms = [(188, 1), (11, 200)] if shoot else [(rune, 200) for rune in (31, 32, 33, 34, 35, 36, 38, 40, 41, 42, 46, 619, 825)]
        ready += [f"give {{s}} {i} {n}" for i, n in arms]
        if shoot:
            ready += [f"send {{s}} 169 {short(n)}" for n in range(12)]
    ways = ["person"] * (4 if person is not None else 0) + ["thing"] * (4 if thing else 0) + ["wall"] * (2 if wall else 0) + ["item"] * 2 + ["take"] * (1 if lying else 0) + ["partner"]
    way = rng.choice(ways)
    if way == "person":
        ready.append(f"visit {{s}} {person} {rng.randrange(9)}")
        wait = rng.choice([45, 45, 90])
        for _ in range(rng.choice([1, 1, 2])):
            acts.append(rng.choice([[f"npc {{s}} 153 {person}"]] * 5 + [[f"npc {{s}} 135 {person} {slot()}"]] * 4 + [[f"npc {{s}} 202 {person}"]]
                + [[f"weak {{s}} {person}", f"npc {{s}} 190 {person}"]] * 2 + [[f"npc {{s}} 190 {person}", "tick 9", f"send {{s}} 187 {short(x + rng.randrange(-3, 4), y + rng.randrange(-3, 4))}"] for x, y, _ in [rng.choice(NPCS[person])]] + [[f"npc {{s}} 50 {person} {short(rng.randrange(48))}"]]))
    elif way == "take":
        x, y = rng.choice(GROUND[lying])
        ready.append(f"tele {{s}} {x + rng.choice([0, 0, 1])} {y}")
        wait = rng.choice([8, 25])
        for _ in range(rng.choice([1, 2])):
            acts.append(rng.choice([[f"send {{s}} 247 {short(x, y, lying)}"]] * 3 + [[f"send {{s}} 53 {short(x, y, lying)}{slot()}"], [f"send {{s}} 249 {short(x, y, lying, 16)}"]]))
    elif way == "partner":
        x, y = (int(n) for n in pick("places", [("120", "300")]))
        ready.append(f"tele {{s}} {x} {y}")
        wait = rng.choice([8, 20])
        for i in range(rng.choice([1, 2])):
            acts.append(([] if i else [f"tele {{o}} {x + 1} {y}", "tick"]) + rng.choice([[f"other {{s}} 113 {{o}} {slot()}"]] * 4 + [["other {s} 171 {o}"], [f"other {{s}} 229 {{o}} {short(rng.randrange(48))}"]]))
    elif way == "thing":
        if rng.random() < .1 and piece.numbers:
            # Something else stands there, as after somebody has used it.
            other = rng.choice(piece.numbers)
            if 0 < other < 1189:
                ready.append(f"thing {{s}} {other} {thing[0]} {thing[1]} 0 0")
        ready.append(f"stand {{s}} {thing[0]} {thing[1]}")
        wait = rng.choice([8, 8, 25])
        for _ in range(rng.choice([1, 1, 2, 3])):
            acts.append(rng.choice([[f"send {{s}} 136 {short(*thing)}"]] * 3 + [[f"send {{s}} 79 {short(*thing)}"]] * 2 + [[f"send {{s}} 115 {short(*thing)}{slot()}"]] * 5))
    elif way == "wall":
        x, y, side = wall
        dx, dy = rng.choice([(0, 0), (-1, 0) if side == 1 else (0, -1), (1, 0) if side == 1 else (0, 1)])
        ready.append(f"tele {{s}} {x + dx} {y + dy}")
        wait = rng.choice([8, 8, 25])
        for _ in range(rng.choice([1, 1, 2])):
            acts.append(rng.choice([[f"send {{s}} 14 {short(x, y)}{side:02x}"], [f"send {{s}} 127 {short(x, y)}{side:02x}"], [f"send {{s}} 161 {short(x, y)}{side:02x}{slot()}"]]))
    else:
        x, y = (int(n) for n in pick("places", [("216", "640")]))
        ready.append(f"tele {{s}} {x} {y}" if rng.random() < .7 else "tele {s} 120 648")
        wait = rng.choice([6, 6, 20])
        for _ in range(rng.choice([1, 2, 3])):
            a = slot()
            ground = short(x, y, held[0]) if held else short(x, y, 10)
            acts.append(rng.choice([[f"send {{s}} 90 {a}"]] * 2 + [[f"send {{s}} 91 {a}{slot()}"]] * 5 + [[f"send {{s}} 246 {a}"], [f"send {{s}} 169 {a}"], [f"send {{s}} 247 {ground}"]]
                + [[f"send {{s}} 53 {ground}{a}"]] * 2 + [[f"send {{s}} 4 {a}{short(rng.randrange(48))}"]]))
    return ready, acts, wait


def change(rng, old):
    """A situation much like an earlier one."""
    ready, acts, wait = old
    ready, acts = list(ready), [list(a) for a in acts]
    for _ in range(rng.choice([1, 1, 2])):
        i = rng.randrange(len(ready))
        words = ready[i].split(" ")
        if words[0] == "auto":
            words[2] = str(rng.randrange(1, 1 << 30))
        elif words[0] == "quest":
            words[3] = str(rng.randrange(-1, 15))
        elif words[0] == "pick":
            words[rng.randrange(2, len(words))] = str(rng.randrange(6))
            words += [str(rng.randrange(5)) for _ in range(rng.choice([0, 1, 2]))]
        elif words[0] == "note":
            words[3] = rng.choice(["-", "-", words[3], {"true": "false", "false": "true"}.get(words[3], str(rng.randrange(6)))])
            if words[3] not in ("true", "false", "-") and not {"getInt", "set"} & KEYS[words[2]]:
                words[3] = "true"
        elif words[0] == "give" and rng.random() < .5:
            words[3] = str(rng.choice([1, 2, 5, 30, 1000]))
        elif words[0] == "give" and i > 2:
            ready.pop(i)
            continue
        ready[i] = " ".join(words)
    ready = [re.sub(r"^(auto \{s\}) \d+", lambda m: f"{m[1]} {rng.randrange(1, 1 << 30)}", line) for line in ready]
    if rng.random() < .3:
        acts.append(rng.choice(acts))
    return ready, acts, wait


FIRST = [line for s in range(PLAYERS) for line in (f"join {s} {KIND}{chr(97 + s)}", "tick")] + ["tick"]
FIRST += [line for s in range(PLAYERS) for line in [f"send {s} 235 0001020002080e03", f"tele {s} 120 648"] + [x.format(s=s) for x in STRONG]] + ["tick 2"]


def play(jobs):
    """The lines of a round, in which each player has a job."""
    lines = [f"back {s} {KIND}{chr(97 + s)}" for s in range(len(jobs))] + ["tick"]
    ready = [[line.format(s=s, o=s ^ 1) for line in ready] for s, (ready, _, _) in enumerate(jobs)]
    # What is put on goes one at a time, since only the first in a tick is. Before anyone goes to where things happen.
    goes = ("visit", "tele", "stand", "meet", "thing", "send")
    lines += [line for r in ready for line in r if line.split(" ")[0] not in goes]
    worn = [[line for line in r if re.match(r"send \d+ 169 ", line)] for r in ready]
    for i in range(max(map(len, worn))):
        lines += [w[i] for w in worn if i < len(w)] + ["tick"]
    lines += [line for r in ready for line in r if line.split(" ")[0] in goes and not re.match(r"send \d+ 169 ", line)] + ["tick 2"]
    for i in range(max(len(acts) for _, acts, _ in jobs)):
        lines += [line.format(s=s, o=s ^ 1) for s, (_, acts, _) in enumerate(jobs) if i < len(acts) for line in acts[i]]
        lines.append(f"tick {max(wait for _, _, wait in jobs)}")
    # What was cut short is over before the next round.
    return lines + [f"send {s} 116 00" for s in range(len(jobs))] + ["tick 2"]


class Explorer:
    def __init__(self, minutes):
        self.end = time.time() + minutes * 60
        self.lock = threading.Lock()
        self.seen, self.problems = set(), set()
        self.kept, self.corpus = [], []
        self.old = json.loads(CORPUS.read_text()) if CORPUS.exists() else []
        self.rows = list(self.old)
        # What earlier runs of the same program saw needs no playing again.
        self.program = hashlib.sha256(PROGRAM.read_bytes()).hexdigest()
        known = json.loads(SEEN.read_text()) if SEEN.exists() else {}
        if known.get("program") == self.program:
            self.seen = set(known["seen"])
            self.corpus = [(f, tuple(made)) for chosen, _ in self.old for f, made in chosen]
            self.old = []
        # Those before there was such a file, without the jobs that they came from.
        for script in [] if self.rows else sorted(OUT.glob(KIND + "-*.txt")):
            self.old += [([], ("back 0" + r).strip().split("\n")) for r in script.read_text().split("\nback 0")[1:]]
        self.places = unreached() or [(f, at) for f, t in enumerate(TEXTS) for at in range(0, len(t), 40)]
        by = {}
        for place in self.places:
            by.setdefault(place[0], []).append(place)
        self.scripts = [*by.values()]
        print(len(self.places), "lines to reach", flush=True)
        self.rounds = 0
        self.number = len(list(OUT.glob(KIND + "-*.txt")))

    def choose(self, rng, long):
        while True:
            if self.corpus and rng.random() < .2:
                f, old = rng.choice(self.corpus[-600:]) if rng.random() < .7 else rng.choice(self.corpus)
                made = change(rng, old)
            else:
                # By lines, or by scripts, so that small ones have their turn as well.
                f, at = rng.choice(self.places if rng.random() < .5 else rng.choice(self.scripts))
                made = job(rng, f, at)
            if (made[2] > 12) == long:
                return f, made

    def work(self, n):
        rng = random.Random(f"{KIND} {self.number} {n}")
        while time.time() < self.end:
            world = subprocess.Popen([*NICE, str(PROGRAM), str(SERVER), "false" if FREE else "true", str(rng.randrange(1 << 30))], text=True, encoding="utf-8",
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, creationflags=LOW, env={**os.environ, "LLVM_PROFILE_FILE": str(TARGET / "runs/%8m.profraw")})
            self.tell(world, FIRST)
            # A new world now and then, since scripts begin in a new one too.
            for _ in range(150):
                if time.time() > self.end:
                    world.stdin.close()
                    world.wait()
                    break
                with self.lock:
                    old = self.old.pop() if self.old else None
                long = rng.random() < .6
                chosen = old[0] if old else [self.choose(rng, long) for _ in range(PLAYERS)]
                lines = old[1] if old else play([j for _, j in chosen])
                answer = self.tell(world, lines)
                if answer is None:
                    print("STOPPED or stuck:", *lines, sep="\n    ")
                    break
                self.note(chosen, lines, *answer, old)
            else:
                # Writes down what ran.
                world.stdin.close()
                world.wait()
            world.kill()

    def tell(self, world, lines):
        watch = threading.Timer(120, world.kill)
        watch.start()
        try:
            world.stdin.write("\n".join(lines) + "\nmark\n")
            world.stdin.flush()
            new, _, problems = world.stdout.readline().partition("|")
            return (set(map(int, new.split())), {re.sub(r"\d+", "#", p) for p in problems.strip().split("\t") if p}) if problems else None
        except OSError:
            return None
        finally:
            watch.cancel()

    def note(self, chosen, lines, new, problems, old):
        with self.lock:
            self.rounds += 1
            fresh, wrong = new - self.seen, problems - self.problems
            self.seen |= fresh
            self.problems |= wrong
            if fresh or wrong:
                if not old:
                    self.kept.append(lines)
                    self.rows.append((chosen, lines))
                self.corpus += chosen
            for p in sorted(wrong):
                print("problem:", p[:200])

    def save(self):
        CORPUS.write_text(json.dumps(self.rows))
        SEEN.write_text(json.dumps({"program": self.program, "seen": sorted(self.seen)}))
        for i in range(0, len(self.kept), ROUNDS):
            lines = (["# free world"] if FREE else []) + FIRST + [line for r in self.kept[i:i + ROUNDS] for line in r]
            (OUT / f"{KIND}-{self.number + i // ROUNDS:03}.txt").write_text("\n".join(lines) + "\n")

    def run(self):
        threads = [threading.Thread(target=self.work, args=(n,)) for n in range(WORKERS)]
        for t in threads:
            t.start()
        began = time.time()
        while any(t.is_alive() for t in threads):
            time.sleep(20)
            print(f"{(time.time() - began) / 60:.1f} min: {self.rounds} rounds, {len(self.kept)} kept, {len(self.seen)} places seen", flush=True)
        self.save()
        subprocess.run([str(TOOLS / "llvm-profdata"), "merge", "--sparse", *map(str, (TARGET / "runs").glob("*.profraw")), "-o", str(TARGET / "all.profdata")], check=True)
        # One for each run, since the next one looks at all of them.
        lcov = TARGET / f"{KIND}-{self.number:03}.lcov"
        with open(lcov, "w") as to:
            subprocess.run([str(TOOLS / "llvm-cov"), "export", "--format=lcov", f"--instr-profile={TARGET / 'all.profdata'}", str(PROGRAM)], check=True, stdout=to)
        subprocess.run([sys.executable, str(ROOT / "oracle/server/ledger.py"), str(lcov), str(TARGET)], check=True)


TARGET = ROOT / "target/explore"
rustc = lambda *args: subprocess.run(["rustc", *args], capture_output=True, text=True, cwd=ROOT).stdout
TOOLS = pathlib.Path(rustc("--print", "sysroot").strip()) / "lib/rustlib" / re.search(r"^host: (\S+)", rustc("-vV"), re.M)[1] / "bin"
CORPUS = TARGET / ("free.json" if FREE else "members.json")
SEEN = TARGET / f"{KIND}-seen.json"
PROGRAM = TARGET / ("debug/examples/explore" + ".exe" * WINDOWS)
if __name__ == "__main__":
    subprocess.run(["cargo", "build", "-q", "-p", "rsc-content", "--example", "explore", "--target-dir", str(TARGET)],
        env={**os.environ, "RUSTFLAGS": "-C instrument-coverage --cfg explore", "LLVM_PROFILE_FILE": os.devnull}, check=True, cwd=ROOT)
    shutil.rmtree(TARGET / "runs", ignore_errors=True)
    Explorer(float(sys.argv[1])).run()
