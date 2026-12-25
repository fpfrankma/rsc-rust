"""Writes scripts that go through the whole game: scenes.py <kind>... Each goes to target/oracle/scenes/<kind>-<number>.txt.
With "free" before its name, a quarter of a kind happens in a world without the members' part.

Several players share a script, each busy with something of their own, since starting a server takes longer than playing.
"""
import json, pathlib, random, re, sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SERVER = ROOT / "reference/openrsc/server"
OUT = ROOT / "target/oracle/scenes"
DEFS = SERVER / "conf/server/defs"
PLAYERS = 8
load = lambda name, key: json.loads((DEFS / name).read_text(encoding="utf-8"))[key]


def spots(name, key):
    """Where things stand, by id."""
    at = {}
    for x in load(f"locs/{name}.json", key):
        place = x.get("pos") or x["start"]
        at.setdefault(x["id"], []).append((place["X"], place["Y"], x.get("direction", 0)))
    return at


NPCS = spots("NpcLocs", "npclocs")
SCENERY = spots("SceneryLocs", "sceneries")
BOUNDARIES = spots("BoundaryLocs", "boundaries")
short = lambda *n: "".join(f"{x & 0xffff:04x}" for x in n)


free = False


made = set()


def save(kind, number, lines):
    name, first = (f"free{kind}", ["# free world"]) if free else (kind, [])
    path, text = OUT / f"{name}-{number:03}.txt", "\n".join(first + lines) + "\n"
    made.add(path)
    # A script that stays as it was keeps its time, so that diff.sh doesn't play the original again.
    if not path.exists() or path.read_text() != text: path.write_text(text)


def write(kind, jobs, start, wait):
    """Shares out jobs, lists of lines with {s} for the slot, over players and scripts. `wait` ticks follow each round."""
    per = PLAYERS * 12
    if free:
        jobs = random.Random(kind).sample(jobs, len(jobs) // 4)
    for number, first in enumerate(range(0, len(jobs), per)):
        rows = jobs[first:first + per]
        lines = []
        for s in range(min(PLAYERS, len(rows))):
            lines += [f"join {s} {kind}{chr(97 + s)}", "tick"]
        lines.append("tick")
        for s in range(min(PLAYERS, len(rows))):
            lines += [f"send {s} 235 0001020002080e03", f"tele {s} 120 648"] + [x.format(s=s) for x in start]
        lines.append("tick 2")
        for i in range(0, len(rows), PLAYERS):
            most = 0
            stages = [r if isinstance(r[0], list) else [r] for r in rows[i:i + PLAYERS]]
            for stage in range(max(map(len, stages))):
                for s, r in enumerate(stages):
                    if stage < len(r):
                        lines += [x.format(s=s) for x in r[stage]]
                lines.append(f"tick {wait if stage == max(map(len, stages)) - 1 else 2}")
        save(kind, number, lines)


STRONG = [f"level {{s}} {skill} 99" for skill in range(18)]


def talk(rng):
    """Everybody is talked to, three times with other answers."""
    jobs = []
    for turn in range(3):
        for npc in sorted(NPCS):
            jobs.append([[f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"visit {{s}} {npc} {turn}"], [f"npc {{s}} 153 {npc}"]])
    write("talk", jobs, STRONG, 45)


def scenery(rng):
    """Everything is used in both ways."""
    jobs = []
    for turn in range(2):
        for thing, places in sorted(SCENERY.items()):
            x, y, _ = places[turn * 7 % len(places)]
            for opcode in (136, 79):
                jobs.append([["clear {s}", f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"stand {{s}} {x} {y}"], [f"send {{s}} {opcode} {short(x, y)}"]])
    write("scenery", jobs, STRONG, 14)


def boundary(rng):
    """Doors, webs and the like, from both sides."""
    jobs = []
    for thing, places in sorted(BOUNDARIES.items()):
        for x, y, way in rng.sample(places, min(3, len(places))):
            for opcode in (14, 127):
                for dx, dy in ((0, 0), (-1, 0) if way == 1 else (0, -1)):
                    jobs.append([[f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"tele {{s}} {x + dx} {y + dy}"], [f"send {{s}} {opcode} {short(x, y)}{way:02x}"]])
    write("boundary", jobs, STRONG, 10)


ITEMS = range(1290)


def items(rng):
    """Every item is used, worn, taken off, dropped and picked up."""
    jobs = []
    for item in ITEMS:
        put = ["clear {s}", f"give {{s}} {item} 3", "tele {s} 216 640", f"auto {{s}} {rng.randrange(1, 1 << 30)}"]
        jobs.append([put, ["send {s} 90 0000"], [], [], ["send {s} 169 0000"], ["send {s} 170 0000"], ["send {s} 169 0000"], ["send {s} 246 0000"], [], [f"send {{s}} 247 {short(216, 640, item)}"]])
    write("items", jobs, STRONG, 3)


def names(enum):
    text = (SERVER / f"src/com/openrsc/server/constants/{enum}.java").read_text(encoding="utf-8")
    return {n: int(i) for n, i in re.findall(r"^\s*([A-Z_0-9]+)\((-?\d+)\)[,;]", text, re.M)}


ITEM, NPC, THING, WALL = names("ItemId"), names("NpcId"), names("SceneryId"), names("BoundaryId")
QUEST = dict(re.findall(r"int (\w+) = (\d+);", (SERVER / "src/com/openrsc/server/constants/Quests.java").read_text(encoding="utf-8")))


def sources():
    """What each script of the original speaks of: file, items, people, scenery."""
    for file in sorted((SERVER / "plugins/com/openrsc/server/plugins/authentic").rglob("*.java")):
        text = file.read_text(encoding="utf-8")
        found = lambda enum, ids: sorted({ids[n] for n in re.findall(enum + r"\.([A-Z_0-9]+)", text) if 0 <= ids.get(n, -1) < 1290})
        numbers = {int(n) for n in re.findall(r"\b\d{1,4}\b", text)}
        yield file, text, found("ItemId", ITEM), [n for n in found("NpcId", NPC) if n in NPCS], sorted(numbers & set(SCENERY))


def some(rng, all, most):
    all = list(all)
    return all if len(all) <= most else rng.sample(all, most)


def combine(rng):
    """Items that the same script speaks of are used on each other."""
    pairs = sorted({p for _, _, items, _, _ in sources() for p in some(rng, ((a, b) for a in items for b in items if a != b), 160)})
    jobs = [[["clear {s}", f"give {{s}} {a} 5", f"give {{s}} {b} 5", f"auto {{s}} {rng.randrange(1, 1 << 30)}"], ["send {s} 91 00000005" if rng.random() < .5 else "send {s} 91 00000001"]] for a, b in some(rng, pairs, 4000)]
    write("combine", jobs, STRONG, 6)


def apply(rng):
    """Items are used on the scenery that the same script speaks of."""
    pairs = sorted({p for _, _, items, _, things in sources() for p in some(rng, ((a, b) for a in items for b in things), 120)})
    jobs = []
    for item, thing in some(rng, pairs, 4000):
        x, y, _ = rng.choice(SCENERY[thing])
        jobs.append([["clear {s}", f"give {{s}} {item} 4", f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"stand {{s}} {x} {y}"], [f"send {{s}} 115 {short(x, y, 0)}"]])
    write("apply", jobs, STRONG, 10)


def among(file, what="int"):
    """The numbers in a file about a skill."""
    return [n for n in dict.fromkeys(map(int, re.findall(rf"<{what}>(\d+)</{what}>", (DEFS / f"extras/{file}.xml").read_text(encoding="utf-8")))) if n < 1290]


# What scripts of skills do not say themselves, since it is in the files about them: tools, materials and where to go.
TRADES = {
    "cooking": ([ITEM["COOKEDMEAT"]] if "COOKEDMEAT" in ITEM else [132], among("ItemCookingDef") + [250, 135, 136, 50, 137, 338, 23], [11, 97, 119, 274, 435, 491]),
    "crafting": ([39, 43, 167, 621, 293, 294, 295, 386, 1026, 1017, 1057, 50, 141], [172, 384, 243, 148, 145, 207, 623, 624, 625, 149, 1244, 1245, 148, 621] + among("ItemGemDef") + among("ItemGemDef", "gemID") + among("ItemCraftingDef")
        + [ITEM[n] for n in ITEM if n.startswith(("UNFIRED", "UNSTRUNG", "UNBLESSED")) and ITEM[n] < 1290], [118, 813, 121, 178, 179]),
    "firemaking": ([166], among("FiremakingDef"), [97, 274]),
    "fishing": ([375, 376, 377, 378, 379, 548, 589, 380, 381], [380, 381, 717, 236], among("ObjectFishing")),
    "fletching": ([13, 676, 280, 381, 637, 167, 1270], among("ItemLogCutDef") + among("ItemBowStringDef") + among("ItemArrowHeadDef") + among("ItemDartTipDef") + [779, 792, 786, 280, 381, 637, 1080, 1013], [121]),
    "herblaw": ([464, 468, 465], among("ItemUnIdentHerbDef") + among("ItemHerbDef") + among("ItemHerbSecond", "secondID") + among("ItemHerbSecond", "unfinishedID") + among("ItemHerbSecond", "potionID") + [466, 467, 604, 337, 772, 1051, 1052, 1053, 1074, 1161, 1176, 1180], [112]),
    "mining": ([156, 1258, 1259, 1260, 1261, 1262], [ITEM[n] for n in ("COAL", "IRON_ORE")], among("ObjectMining") + [588, 269, 770, 1026, 1227]),
    "smithing": ([168, 1057, 168], [150, 151, 152, 153, 154, 155, 202, 383, 409, 169, 170, 171, 173, 174, 408, 172, 384, 1276, 1277, 690, 795, 625, 624], [118, 813, 50, 177, 1285, 1006, 1146]),
    "woodcutting": ([87, 12, 88, 428, 203, 204, 405, 1172], [14], among("ObjectWoodcutting") + [310, 1086, 1091, 1092, 1099, 1100, 88]),
}


def work(rng):
    """Every trade, one step at a time: each material with each tool and at each place of work, with what else it takes at hand.

    Things are given one at a time, since several of what doesn't stack would otherwise share one place."""
    one = lambda item, n=1: [f"give {{s}} {item} 1"] * n
    safe = lambda thing: next(((x, y) for x, y, _ in SCENERY.get(thing, []) if y >= 480), None)
    jobs = []

    def add(held, go, act):
        level = [f"current {{s}} {skill} {rng.choice([1, 10, 25, 45])}" for skill in range(6, 18)] if rng.random() < .15 else [f"current {{s}} {skill} 99" for skill in range(6, 18)]
        jobs.append([["clear {s}", "tired {s} " + ("75000" if rng.random() < .04 else "0"), f"quest {{s}} {CANNON_QUEST} {rng.choice([-1, -1, 0])}"] + level + held[:29] + [f"auto {{s}} {rng.randrange(1, 1 << 30)}"] + go] + act)

    beside = {
        "smithing": one(155, 8) + one(1057) + one(168),
        "crafting": [line for i in (293, 295, 294, 386, 1026, 1017, 167, 39) for line in one(i)] + ["give {s} 43 20", "give {s} 207 1", "give {s} 623 1", "give {s} 624 1"],
        "cooking": [], "herblaw": one(464) + one(468) + one(465), "fletching": one(13) + ["give {s} 381 50", "give {s} 280 50"],
    }
    for skill, more in beside.items():
        tools, materials, places = TRADES[skill]
        materials = [i for i in dict.fromkeys(materials) if i < 1290]
        for thing in places:
            for item in materials:
                spot = safe(thing)
                go = [f"stand {{s}} {spot[0]} {spot[1]}"] if spot else [f"thing {{s}} {thing} 125 640 0 0", "stand {s} 125 640"]
                x, y = spot or (125, 640)
                for _ in range(8 if skill == "smithing" and thing in (50, 177) and 169 <= item <= 174 or thing == 118 and item in (172, 384) else 1):
                    others = [line for i in ((150, 202) if skill == "smithing" else rng.sample(materials, min(3, len(materials)))) if i != item for line in one(i)]
                    add(one(item, 6) + more + others, go, [[f"send {{s}} 115 {short(x, y, 0)}"]])
        pairs = [(a, b) for a in dict.fromkeys(tools + materials) for b in materials if a != b]
        for a, b in some(rng, pairs, 900):
            add(one(a) + one(b, 5) + one(a, 4) + more, ["tele {s} 216 640"], [[f"send {{s}} 91 {short(*rng.choice([(0, 1), (1, 0)]))}"]])
    for n, item in enumerate(TRADES["firemaking"][1] * 6):
        x, y = 100 + n % 8 * 3, 640 + n // 8 % 6 * 3
        add(one(item, 3) + one(166), [f"tele {{s}} {x} {y}"], [["send {s} 246 0000"], [], [f"send {{s}} 53 {short(x, y, item)}0002"]] if n % 4 else [[f"send {{s}} 91 00000003"]])
    for skill in ("mining", "woodcutting", "fishing"):
        tools, _, places = TRADES[skill]
        for thing in dict.fromkeys(places):
            for tool in dict.fromkeys(tools):
                spots = [p for p in SCENERY.get(thing, []) if p[1] >= 480]
                if spots and thing < 1189:
                    x, y, _ = rng.choice(spots)
                    add(one(tool) + ["give {s} 380 20", "give {s} 381 20"], [f"stand {{s}} {x} {y}"], [[rng.choice([f"send {{s}} 136 {short(x, y)}"] * 3 + [f"send {{s}} 79 {short(x, y)}", f"send {{s}} 115 {short(x, y, 0)}"])]])
    write("work", jobs, STRONG, 18)


CANNON_QUEST = re.search(r"int DWARF_CANNON = (\d+);", (SERVER / "src/com/openrsc/server/constants/Quests.java").read_text(encoding="utf-8"))[1]


def present(rng):
    """Items are given to the people that the same script speaks of."""
    pairs = sorted({p for _, _, items, people, _ in sources() for p in some(rng, ((a, b) for a in items for b in people), 60)})
    jobs = [[["clear {s}", f"give {{s}} {item} 2", f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"visit {{s}} {npc} 0"], [f"npc {{s}} 135 {npc} 0000"]] for item, npc in some(rng, pairs, 2500)]
    write("present", jobs, STRONG, 20)


def quests(rng):
    """The people of each quest are talked to at every stage of it, with and without its things."""
    ids = dict(re.findall(r"int (\w+) = (\d+);", (SERVER / "src/com/openrsc/server/constants/Quests.java").read_text(encoding="utf-8")))
    jobs = []
    for file, text, items, people, _ in sources():
        for quest in sorted({int(ids[n]) for n in re.findall(r"Quests\.([A-Z_]+)", text) if n in ids and int(ids[n]) < 50}):
            last = max([int(n) for n in re.findall(r"(?:case|[sS]tage\w*\([^()]*\)\s*[=<>!]=?|, )\s*(\d{1,2})\b", text) if int(n) < 20] or [3])
            for stage in range(-1, min(last, 14) + 1):
                for npc in some(rng, people, 6):
                    things = some(rng, items, 6) if rng.random() < .6 else []
                    jobs.append([["clear {s}"] + [f"give {{s}} {i} {rng.choice([1, 1, 5])}" for i in things] + [f"quest {{s}} {quest} {stage}", f"auto {{s}} {rng.randrange(1, 1 << 30)}", f"visit {{s}} {npc} 0"], [f"npc {{s}} 153 {npc}"]])
    rng.shuffle(jobs)
    write("quests", jobs, STRONG + ["give {s} 10 5000"], 40)


BLADES = [81, 593, 594, 112, 401, 397]


def fight(rng):
    """Everybody is attacked, by the strong with a blade, by archers and by beginners."""
    jobs = []
    for npc in sorted(NPCS):
        for way in ("blade", "bow", "bare"):
            ready = [f"current {{s}} {skill} {99 if way != 'bare' else 3}" for skill in range(7)] + ["clear {s}", f"send {{s}} 29 {rng.randrange(4):02x}"]
            if way == "blade":
                ready += [f"give {{s}} {rng.choice(BLADES)} 1", "send {s} 169 0000"]
            if way == "bow":
                ready += ["give {s} 188 1", f"give {{s}} {rng.choice([11, 638, 640, 642, 644, 646])} 50", "send {s} 169 0000"]
            jobs.append([ready + [f"visit {{s}} {npc} {rng.randrange(9)}"], [f"npc {{s}} 190 {npc}"], [], [], [], [f"npc {{s}} 190 {npc}"]])
    write("fight", jobs, STRONG, 25)


def magic(rng):
    """Every spell on everything that spells go on."""
    runes = [f"give {{s}} {i} 5000" for i in list(range(31, 43)) + [619, 825]] + [f"give {{s}} {i} 1" for i in (614, 615, 616, 1000, 1216, 1217, 1218)]
    jobs = []
    for spell in range(50):
        jobs.append([["tele {s} 216 640"], [f"send {{s}} 137 {short(spell)}"]])
        for npc in rng.sample(sorted(NPCS), 6):
            jobs.append([[f"visit {{s}} {npc} 0"], [f"npc {{s}} 50 {npc} {short(spell)}"]])
        for slot in range(0, 24, 5):
            jobs.append([["tele {s} 216 640"], [f"send {{s}} 4 {short(slot, spell)}"]])
        x, y, _ = rng.choice(SCENERY[rng.choice(sorted(SCENERY))])
        jobs.append([[f"stand {{s}} {x} {y}"], [f"send {{s}} 99 {short(x, y, spell)}"]])
        jobs.append([["tele {s} 216 640", "give {s} 20 1"], ["send {s} 246 001d"], [f"send {{s}} 249 {short(216, 640, 20, spell)}"]])
        jobs.append([["tele {s} 216 640"], [f"send {{s}} 158 {short(217, 640, spell)}"]])
        jobs.append([[f"tele {{s}} 1{spell + 10} 660"], [f"other {{s}} 229 {rng.randrange(PLAYERS)} {short(spell)}"]])
    write("magic", jobs, STRONG + ["clear {s}"] + runes, 5)


def crowd(rng):
    """Players among themselves: trades, duels, following, fights in the wilderness, chat, prayers, settings, walking."""
    for number in range(6 if free else 24):
        wild = number % 2
        lines = []
        for s in range(PLAYERS):
            lines += [f"join {s} crowd{chr(97 + s)}", "tick"]
        x, y = (120, 300) if wild else (120, 648)
        for s in range(PLAYERS):
            lines += [f"send {s} 235 0001020002080e03", f"tele {s} {x + s % 3} {y + s // 3}"] + [f"level {s} {k} {rng.choice([1, 20, 60, 99])}" for k in range(7)]
            lines += [f"give {s} {i} {n}" for i, n in ((10, 1000), (81, 1), (188, 1), (11, 100), (132, 3), (31, 500), (33, 500), (35, 500), (4, 1), (370, 2))] + [f"auto {s} {rng.randrange(1, 1 << 30)}"]
        # Some go through trades and duels step by step, the rest do whatever.
        for _ in range(160):
            for s in range(PLAYERS):
                o = rng.choice([p for p in range(PLAYERS) if p != s]) if rng.random() < .3 else s ^ 1
                x2, y2 = x + rng.randrange(-2, 5), y + rng.randrange(-2, 5)
                lines += rng.choice([
                    [f"other {s} 142 {o}", f"other {o} 142 {s}"], [f"other {s} 142 {o}", f"other {o} 142 {s}"],
                    [f"send {s} 46 01{short(10)}{rng.randrange(1, 50):08x}"], [f"send {s} 46 02{short(132)}00000001{short(4)}00000001"],
                    [f"send {s} 55", f"send {o} 55"], [f"send {s} 104", f"send {o} 104"], [f"send {s} 55", f"send {o} 55", "tick", f"send {s} 104", f"send {o} 104"], [f"send {s} 230"],
                    [f"other {s} 103 {o}", f"other {o} 103 {s}"], [f"send {s} 8 " + "".join(rng.choice(["00", "01"]) for _ in range(4))],
                    [f"send {s} 33 01{short(10)}{rng.randrange(1, 50):08x}"], [f"send {s} 176", f"send {o} 176"], [f"send {s} 77", f"send {o} 77"], [f"send {s} 197"],
                    [f"other {s} 165 {o}"], [f"other {s} 171 {o}"], [f"other {s} 229 {o} {short(rng.choice([0, 2, 4, 6]))}"], [f"other {s} 113 {o} {short(rng.randrange(12))}"],
                    [f"send {s} 187 {short(x2, y2)}"], [f"send {s} 187 {short(x2, y2)}"], [f"send {s} 187 {short(x2, y2)}{rng.choice(['0100', '00ff', 'ff01', '0202'])}"],
                    [f"send {s} 60 {rng.randrange(14):02x}"], [f"send {s} 254 {rng.randrange(14):02x}"], [f"send {s} 29 {rng.randrange(4):02x}"], [f"send {s} 111 {rng.choice([0, 2, 3]):02x}{rng.randrange(2):02x}"],
                    [f"send {s} 169 {short(rng.randrange(12))}"], [f"send {s} 170 {short(rng.randrange(12))}"], [f"send {s} 90 {short(rng.randrange(12))}"], [f"send {s} 246 {short(rng.randrange(12))}"],
                    [f"send {s} 64 " + "".join(rng.choice(["00", "01"]) for _ in range(4))], [f"send {s} 216 {rng.randbytes(rng.randrange(1, 20)).hex()}"],
                ])
            lines.append(f"tick {rng.choice([1, 1, 2, 4])}")
        save("crowd", number, lines)


def trawler(rng):
    """The boat from Port Khazard: crews that keep it afloat, crews that do not, and people who leave halfway."""
    for number in range(12):
        crew = [1, 2, 3, 8, 8, 8][number % 6]
        care = [.9, .9, .5, .9, .5, 0][number % 6]
        lines = [line for s in range(crew) for line in (f"join {s} trawler{chr(97 + s)}", "tick")] + ["tick"]
        for s in range(crew):
            lines += [f"send {s} 235 0001020002080e03", f"visit {s} {NPC['MURPHY_LAND']} 0", f"level {s} 10 {rng.choice([1, 15, 40, 76, 99])}", f"level {s} 3 50"]
            lines += [f"give {s} {ITEM['BAILING_BUCKET']} 1"] * 2 + [f"give {s} {ITEM['ROPE']} 1"] * 6 + [f"give {s} {ITEM['SWAMP_PASTE']} 400", f"note {s} fishingtrawler true"]
        for trip in range(2):
            east = rng.random() < .5
            for s in range(crew):
                # "yes, lets do it", then east or west.
                lines += [f"visit {s} {NPC['MURPHY_LAND']} 0", f"npc {s} 153 {NPC['MURPHY_LAND']}"]
            for t in range(40):
                lines += [f"send {s} 116 {1 if t < 13 or s % 4 == 3 or not east else 0:02x}" for s in range(crew)] + ["tick"]
            for t in range(330):
                for s in range(crew):
                    if rng.random() < care:
                        # Both boats are tried, afloat and going under. What is not near does nothing.
                        x, y = rng.choice([(270, 740), (318, 740), (245, 727), (293, 727)])
                        lines += rng.choice([
                            [f"send {s} 90 {short(rng.randrange(2))}"], [f"send {s} 90 {short(rng.randrange(2))}"],
                            [f"send {s} 136 {short(x + rng.randrange(1, 8), y + rng.choice([1, 3]))}"], [f"send {s} 136 {short(x + rng.randrange(1, 8), y + rng.choice([1, 3]))}"],
                            [f"send {s} 136 {short(*rng.choice([p for i in (1101, 1102) for p in SCENERY.get(i, [(0, 0, 0)])])[:2])}"] if rng.random() < .5 else [],
                            [f"send {s} 187 {short(x + rng.randrange(1, 8), y + rng.randrange(1, 4))}"],
                        ])
                    elif rng.random() < .02:
                        lines += rng.choice([[f"npc {s} 153 {NPC['MURPHY_BOAT']}", f"auto {s} {rng.randrange(1, 1 << 30)}"], [f"drop {s}"] if number > 5 else [], [f"send {s} 136 {short(*p[:2])}" for p in SCENERY.get(1070, [])]])
                lines.append("tick 4")
            for s in range(crew):
                lines += [f"back {s} trawler{chr(97 + s)}", "tick", f"auto {s} 0"]
            for _ in range(2):
                for s in range(crew):
                    x, y, _ = SCENERY[1106][0]
                    lines += [f"stand {s} {x} {y}", f"send {s} 136 {short(x, y)}"]
                lines.append("tick 150")
        save("trawler", number, lines)


def name_hash(name):
    n = 0
    for c in name:
        n = n * 37 + (ord(c) - 96 if c.isalpha() else ord(c) - 21 if c.isdigit() else 0)
    return f"{n:016x}"


def social(rng):
    """Friends, private messages, reports, sleep, and leaving and coming back with all of it."""
    for number in range(16):
        names = [f"social{chr(97 + s)}" for s in range(PLAYERS)]
        lines = [line for s, name in enumerate(names) for line in (f"join {s} {name}", "tick")] + ["tick"]
        for s in range(PLAYERS):
            lines += [f"send {s} 235 0001020002080e03", f"tele {s} {120 + s % 3} {648 + s // 3}" if rng.random() < .8 else f"tele {s} 216 740"]
            lines += [f"give {s} {i} {n}" for i, n in ((ITEM["SLEEPING_BAG"], 1), (10, 1000), (81, 1), (376, 1))] + [f"bank {s} 10 {rng.randrange(1, 100000)}", f"bank {s} 132 5"]
            lines += [f"tired {s} {rng.choice([0, 100, 9000, 40000, 74999, 75000])}", f"quest {s} {rng.randrange(17)} {rng.choice([-1, 1, 2])}", f"note {s} something {rng.choice(['3', 'true', '9999999999L', 'words'])}"]
        beds = [(x, y) for i in (14, 15, 1035, 1162) for x, y, _ in SCENERY.get(i, [])]
        for _ in range(140):
            for s in range(PLAYERS):
                if rng.random() < .3:
                    continue
                who = name_hash(rng.choice(names + ["nobody", "", "a", "global", "zzzzzzzzzzzz"]) if rng.random() < .3 else names[s ^ 1])
                words = rng.choice([b"asleep", b"asleep", b"ASLEEP\n", b"-null-", b"awake", b"", b"asleep  "]).hex()
                bed = rng.choice(beds)
                lines += rng.choice([
                    [f"send {s} 195 {who}"], [f"send {s} 195 {who}"], [f"send {s} 167 {who}"], [f"send {s} 132 {who}"], [f"send {s} 241 {who}"],
                    [f"send {s} 218 {who}{rng.randbytes(rng.randrange(1, 60)).hex()}"], [f"send {s} 218 {who}{rng.randbytes(rng.randrange(1, 12)).hex()}"], [f"send {s} 218 {who}"],
                    [f"send {s} 216 {rng.randbytes(rng.randrange(1, 80)).hex()}"], [f"send {s} 64 " + "".join(rng.choice(["00", "00", "01"]) for _ in range(4))],
                    [f"send {s} 206 {who}{rng.randrange(1, 14):02x}{rng.randrange(2):02x}"], [f"send {s} 206 {who}{rng.randrange(1, 14):02x}{rng.randrange(2):02x}"],
                    [f"send {s} 90 0000"], [f"send {s} 90 0000", "tick 2", f"send {s} 45 {words}"], [f"send {s} 45 {words}"], [f"send {s} 45 {words}"],
                    [f"stand {s} {bed[0]} {bed[1]}", f"send {s} 136 {short(*bed)}", "tick 3", f"send {s} 45 {words}"], [f"tired {s} {rng.randrange(75001)}"],
                    [f"send {s} 163 {short(2, rng.randrange(9), rng.randrange(5), rng.randrange(9), rng.randrange(5))}"], [f"send {s} 38 {rng.choice([b'help', b'online', b'x y z', b'']).hex()}"],
                    [f"send {s} 102", "tick 2", f"send {s} 31", "tick 3", f"back {s} {names[s]}", "tick 2"], [f"send {s} 31"], [f"send {s} 102"], [f"drop {s}", "tick 2", f"back {s} {names[s]}", "tick 2"], [f"back {s} {names[s]}", "tick"],
                    [f"tele {s} {120 + rng.randrange(40)} {640 + rng.randrange(20)}"], [f"tele {s} {120 + rng.randrange(3)} {640 + rng.randrange(3)}"],
                ])
            lines.append(f"tick {rng.choice([1, 1, 2, 5, 40 if rng.random() < .2 else 3])}")
        save("social", number, lines)


def wild(rng):
    """Packets that make no sense, as from a broken client."""
    sizes = {67: 0, 16: 4, 187: 4, 31: 0, 102: 0, 59: 4, 29: 1, 116: 1, 235: 8, 132: 8, 195: 8, 218: 12, 167: 8, 241: 8, 176: 0, 33: 7, 77: 0, 14: 5, 127: 5, 180: 7, 161: 7, 153: 2, 202: 2, 190: 2, 50: 4, 135: 4,
        229: 4, 113: 4, 171: 2, 103: 2, 142: 2, 165: 2, 249: 8, 53: 8, 91: 4, 170: 2, 169: 2, 90: 2, 246: 2, 137: 2, 158: 6, 136: 4, 79: 4, 99: 6, 115: 6, 166: 0, 236: 6, 221: 6, 55: 0, 230: 0, 46: 7, 104: 0,
        60: 1, 254: 1, 111: 2, 216: 5, 38: 6, 64: 4, 206: 10, 212: 0, 22: 8, 23: 8, 45: 6, 4: 4, 8: 4, 197: 0, 247: 6, 163: 6}
    number_of = lambda: rng.choice([0, 0, 1, 2, 5, 0xffff, 0x8000, 0x7fff, rng.randrange(65536), rng.randrange(40), 120, 648])
    for number in range(16):
        lines = [line for s in range(PLAYERS) for line in (f"join {s} wild{chr(97 + s)}", "tick")] + ["tick"]
        ready = lambda s: [f"send {s} 235 0001020002080e03", f"tele {s} {120 + s % 3} {648 + s // 3}"] + [f"level {s} {k} 90" for k in range(7)] + [f"give {s} {i} {n}" for i, n in ((10, 1000), (81, 1), (11, 100), (31, 500), (33, 500), (4, 1))]
        for s in range(PLAYERS):
            lines += ready(s)
        lines.append("tick 2")
        for _ in range(250):
            for s in range(PLAYERS):
                opcode, size = rng.choice(list(sizes.items())) if rng.random() < .97 else (rng.randrange(256), rng.randrange(9))
                if opcode in (31, 102) and rng.random() < .8:
                    continue
                size = size if rng.random() < .8 else max(0, size + rng.randrange(-3, 12))
                body = (bytes([rng.randrange(256)]) if size % 2 or rng.random() < .1 else b"") + b"".join(number_of().to_bytes(2, "big") for _ in range(size // 2))
                lines.append(f"send {s} {opcode} {body.hex()}".rstrip())
            lines.append(f"tick {rng.choice([1, 1, 2, 3])}")
            if rng.random() < .15:
                lines += [f"back {s} wild{chr(97 + s)}" for s in range(PLAYERS)] + ["tick 2"]
        save("wild", number, lines)



SKILLS = "attack defense strength hits ranged prayer magic cooking woodcut fletching fishing firemaking crafting smithing mining herblaw agility thieving".split()
STACKS = {d["id"] for d in load("ItemDefs.json", "item") if d["isStackable"]}


def act(line, rng, dirty):
    """One line of acts.txt as rows of (tick, command with {s}), and how long it takes. `dirty` gathers what to undo."""
    known = {**{f"NPC:{k}": v for k, v in NPC.items()}, **{f"ITEM:{k}": v for k, v in ITEM.items()}}
    number = lambda word, kind: int(word) if word.lstrip("-").isdigit() else known.get(f"{kind}:{word}", (THING if kind == "THING" else WALL if kind == "WALL" else {}).get(word))
    
    def item(word, kind="ITEM"):
        found = number(word, kind)
        assert found is not None, word
        return found

    npc = lambda word: item(word, "NPC")
    rows, t, bag = [], 0, []
    put = lambda *what: rows.extend((t, w) for w in what)
    slot = lambda w: bag.index(item(w)) if item(w) in bag else 29
    put("clear {s}", "tired {s} 0", "current {s} 3 99", "current {s} 5 99", *(f"note {{s}} {k} -" for k in sorted(dirty) if not k.isdigit()), *(f"quest {{s}} {k} 0" for k in sorted(dirty) if k.isdigit()))
    dirty.clear()
    put(f"auto {{s}} {rng.randrange(1, 1 << 30)}")
    act.last = 25
    line = re.sub(r"(\d+)x \[(.*?)\]", lambda m: ";".join([m[2]] * int(m[1])), line)
    for part in line.split(";"):
        op, *w = part.split()
        if op == "q": put(f"quest {{s}} {QUEST[w[0]]} {w[1]}"); dirty.add(str(QUEST[w[0]]))
        elif op == "c": put(f"note {{s}} {w[0]} {w[1]}"); dirty.add(w[0])
        elif op in ("g", "wear"):
            i, n = item(w[0]), int(w[1]) if len(w) > 1 else 1
            for _ in range(1 if i in STACKS else n):
                put(f"give {{s}} {i} {n if i in STACKS else 1}")
                if i not in STACKS or i not in bag: bag.append(i)
            if op == "wear": t += 1; put(f"send {{s}} 169 {short(slot(w[0]))}"); t += 1
        elif op == "p": put("pick {s} " + " ".join(w))
        elif op == "auto": put(f"auto {{s}} {rng.randrange(1, 1 << 30)}")
        elif op == "w": t += int(w[0]); act.last = 0
        elif op == "at": put(f"stand {{s}} {w[0]} {w[1]}"); t += 1
        elif op == "go": put(f"tele {{s}} {w[0]} {w[1]}"); t += 1
        elif op == "v": put(f"visit {{s}} {npc(w[0])} {w[1] if len(w) > 1 else 0}"); t += 1
        elif op == "m": put(f"meet {{s}} {npc(w[0])}"); t += 1
        elif op == "t": put(f"npc {{s}} 153 {npc(w[0])}"); act.last = 90
        elif op == "k": put(f"npc {{s}} 190 {npc(w[0])}")
        elif op == "op": put(f"npc {{s}} 202 {npc(w[0])}"); act.last = 40
        elif op == "weak": put(f"weak {{s}} {npc(w[0])}")
        elif op == "u": put(f"npc {{s}} 135 {npc(w[1])} {short(slot(w[0]))}"); act.last = 60
        elif op == "s": put(f"npc {{s}} 50 {npc(w[1])} {short(int(w[0]))}")
        elif op == "ui": put(f"send {{s}} 91 {short(slot(w[0]), slot(w[1]) if w[0] != w[1] else slot(w[0]) + 1)}")
        elif op == "uo": put(f"send {{s}} 115 {short(int(w[1]), int(w[2]), slot(w[0]))}")
        elif op == "uk": put(f"send {{s}} 53 {short(int(w[2]), int(w[3]), item(w[1]), slot(w[0]))}")
        elif op == "runes":
            for i in (*range(31, 43), 46, 619, 825): put(f"give {{s}} {i} 5000"); bag.append(i)
        elif op == "ss": put(f"send {{s}} 137 {short(int(w[0]))}")
        elif op == "si": put(f"send {{s}} 4 {short(slot(w[1]), int(w[0]))}")
        elif op == "st":
            x, y, _ = SCENERY[number(w[1], "THING")][int(w[2]) if len(w) > 2 else 0]
            put(f"stand {{s}} {x} {y}"); t += 2; put(f"send {{s}} 99 {short(x, y, int(w[0]))}")
        elif op == "walk": put(f"send {{s}} 187 {short(int(w[0]), int(w[1]))}")
        elif op in ("ut", "ot", "ot2"):
            thing = number(w[1] if op == "ut" else w[0], "THING"); places = SCENERY.get(thing)
            assert places, part
            x, y, _ = places[int(w[-1]) if len(w) > (2 if op == "ut" else 1) else 0]
            put(f"stand {{s}} {x} {y}"); t += 2
            put(f"send {{s}} 115 {short(x, y, slot(w[0]))}" if op == "ut" else f"send {{s}} {136 if op == 'ot' else 79} {short(x, y)}")
        elif op in ("o", "o2"): put(f"send {{s}} {136 if op == 'o' else 79} {short(int(w[0]), int(w[1]))}")
        elif op in ("b", "b2", "ub"):
            # Door, place, side (1 is the far one).
            if op == "ub": i, *w = w
            x, y, way = BOUNDARIES[number(w[0], "WALL")][int(w[1]) if len(w) > 1 else 0]
            far = len(w) > 2 and w[2] == "1"
            put(f"tele {{s}} {x - (far and way == 1)} {y - (far and way != 1)}"); t += 2
            put(f"send {{s}} {dict(b=14, b2=127, ub=161)[op]} {short(x, y)}{way:02x}" + (short(slot(i)) if op == "ub" else ""))
        elif op in ("door", "door2"): put(f"send {{s}} {14 if op == 'door' else 127} {short(int(w[0]), int(w[1]))}{int(w[2]):02x}")
        elif op in ("i", "drop", "off"): put(f"send {{s}} {dict(i=90, drop=246, off=170)[op]} {short(slot(w[0]))}")
        elif op == "take": put(f"send {{s}} 247 {short(int(w[1]), int(w[2]), item(w[0]))}")
        elif op == "l": put(f"current {{s}} {SKILLS.index(w[0])} {w[1]}")
        elif op == "bank": put(f"bank {{s}} {item(w[0])} {w[1]}")
        elif op == "raw": put(" ".join([w[0], "{s}", *(x for x in w[1:] if x != "{s}")]))
        else: raise SystemExit(f"acts.txt: {part}")
        if op in ("t", "k", "op", "weak", "u", "s", "ss", "si", "st", "ui", "uk", "uo", "ut", "ot", "ot2", "o", "o2", "b", "b2", "ub", "door", "door2", "i", "drop", "off", "take"): t += 2
    return rows, t + act.last


def acts(rng):
    """What acts.txt says, by hand, for what the other kinds do not reach. A player does one part of it after the other."""
    parts, name = {}, None
    for line in (pathlib.Path(__file__).parent / "acts.txt").read_text(encoding="utf-8").splitlines():
        line = line.split("#")[0].strip()
        if line.startswith("=="): name = line[2:].strip(); parts.setdefault(name, [])
        elif line:
            times = re.match(r"\*(\d+) ", line)
            line = line[times.end():] if times else line
            many = [x.split("|") for x in re.findall(r"<(.*?)>", line)]
            for k in range(max(map(len, many), default=1)):
                each = iter(many)
                parts[name] += [re.sub(r"<.*?>", lambda _: (x := next(each))[k % len(x)].strip(), line)] * (int(times[1]) if times else 1)
    # "== name !" starts a new script as well, so that parts can be added without changing the scripts before them.
    groups = [[]]
    for part in parts.items():
        if len(groups[-1]) == PLAYERS or part[0].endswith("!"): groups.append([])
        groups[-1].append(part)
    for number, group in enumerate(groups):
        lines, rows = [], []
        for s, (name, jobs) in enumerate(group):
            lines += [f"join {s} acts{chr(97 + s)}", "tick"]
            t, dirty = 3, set()
            for job in jobs:
                try:
                    done, length = act(job, rng, dirty)
                except (AssertionError, KeyError, IndexError, TypeError, ValueError) as e:
                    raise SystemExit(f"acts.txt, {name}: {job}\n{e!r}")
                rows += [(t + at, s, n, line.format(s=s)) for n, (at, line) in enumerate(done)]
                t += length
            print(f"  acts-{number:03} player {s}: {name}, {len(jobs)} jobs, {t} ticks")
        lines.append("tick")
        for s in range(len(group)):
            lines += [f"send {s} 235 0001020002080e03", f"tele {s} 120 648"] + [x.format(s=s) for x in STRONG]
        now = 0
        for t, _, _, line in sorted(rows, key=lambda r: r[0]):
            if t > now: lines.append(f"tick {t - now}"); now = t
            lines.append(line)
        save("acts", number, lines + ["tick 100"])


def full_net(rng):
    """The boat with a crew that knows what it does, until Murphy turns back. Some close the holes, the rest bail."""
    for number, crew in enumerate((4, 8, 8)):
        lines = [line for s in range(crew) for line in (f"join {s} trawler{chr(97 + s)}", "tick")] + ["tick"]
        for s in range(crew):
            lines += [f"send {s} 235 0100010202080e00", f"level {s} 10 {rng.choice([1, 40, 76, 99])}", f"give {s} {ITEM['BAILING_BUCKET']} 1", f"give {s} {ITEM['SWAMP_PASTE']} 900"]
            lines += [f"give {s} {ITEM['ROPE']} 1"] * 6 + [f"note {s} fishingtrawler true", f"visit {s} {NPC['MURPHY_LAND']} 0", f"npc {s} 153 {NPC['MURPHY_LAND']}"]
        for t in range(40):
            lines += [f"send {s} 116 {1 if t < 13 else 0:02x}" for s in range(crew)] + ["tick"]
        fill = crew * 3 // 4
        for t in range(1200):
            for s in range(crew):
                if s < fill and t % 2 == 0:
                    k = (t // 2 + s * 14 // fill) % 14
                    lines += [f"tele {s} {271 + k // 2} 742", f"send {s} 136 {short(271 + k // 2, 741 + k % 2 * 2)}"]
                elif s >= fill and t % 2: lines.append(f"send {s} 90 0000")
                if s == 0 and t % 60 == 59:
                    for i in (1101, 1102): lines += [f"stand 0 {x} {y}\nsend 0 136 {short(x, y)}\ntick 4" for x, y, _ in SCENERY.get(i, []) if 270 <= x <= 278]
            lines.append("tick")
        for _ in range(3):
            for s in range(crew):
                x, y, _ = SCENERY[1106][0]
                lines += [f"auto {s} 0", f"stand {s} {x} {y}", f"send {s} 136 {short(x, y)}"]
            lines.append("tick 150")
        save("full_net", number, lines)


def duel(rng):
    """Duels from the first request to the end, with every mix of rules, with stakes, and with the ways out of one."""
    ends = ["dies", "dies", "dies", "flees", "leaves", "magic", "bow", "prayer"]
    for number in range(2 if free else 6):
        lines = [line for s in range(PLAYERS) for line in (f"join {s} duel{chr(97 + s)}", "tick")] + ["tick"]
        for s in range(PLAYERS): lines += [f"send {s} 235 0100010202080e00"] + [x.format(s=s) for x in STRONG[:7]]
        for turn in range(16):
            for s in range(PLAYERS):
                lines += [f"clear {s}", f"current {s} 3 99", f"current {s} 5 99", f"tired {s} 0", f"tele {s} {120 + s // 2 * 8 + s % 2} {648 + number}"]
                lines += [f"give {s} {i} {n}" for i, n in ((10, 5000), (81, 1), (188, 1), (11, 200), (31, 500), (33, 500), (35, 500), (132, 1), (132, 1), (373, 1))]
            lines.append("tick 2")
            for s in rng.sample(range(PLAYERS), 3): lines.append(f"send {s} 169 {short(1)}")
            lines.append("tick")
            pairs = [(a, a + 1) for a in range(0, PLAYERS, 2)]
            rules = {a: [(turn + number * 5 + a) >> k & 1 for k in range(4)] for a, _ in pairs}
            end = {a: ends[(turn + a + number * 3) % len(ends)] for a, _ in pairs}
            step = lambda f, wait=1: lines.extend([*(x for a, b in pairs for x in f(a, b)), f"tick {wait}"])
            step(lambda a, b: [f"other {a} 103 {b}"], 2)
            step(lambda a, b: [f"other {b} 103 {a}"], 2)
            step(lambda a, b: [f"send {a} 8 " + "".join(f"{x:02x}" for x in rules[a])], 2)
            stake = lambda: rng.choice([[(10, rng.randrange(1, 5000))], [(10, 100), (373, 1)], [(33, 50)], [(33, 50), (10, 7)], [(132, 2)], [(81, 1)], [(10, 9000)] if turn % 5 == 4 else [], []])
            offer = lambda s, what: [f"send {s} 33 {len(what):02x}" + "".join(f"{short(i)}{n:08x}" for i, n in what)]
            step(lambda a, b: offer(a, stake()), 2)
            step(lambda a, b: offer(b, stake()), 2)
            if turn % 4 == 3: step(lambda a, b: [f"send {b} 8 " + "".join(f"{x:02x}" for x in rules[a])], 2)
            step(lambda a, b: [f"send {a} 176"], 1)
            step(lambda a, b: [f"send {b} 176"], 2)
            step(lambda a, b: [f"send {b} 77"] if turn % 7 != 6 else [f"send {b} 197"], 1)
            step(lambda a, b: [f"send {a} 77"], 6)
            for round in range(9):
                def fight(a, b):
                    if end[a] == "dies": return [f"current {b if round % 2 else a} 3 {2 if round > 2 else 60}"]
                    if end[a] == "flees": return [f"send {a} 187 {short(124 + a * 4, 652 + number)}"]
                    if end[a] == "leaves": return [f"send {b} 102"] if round < 4 else [f"drop {b}"] if round == 4 else []
                    if end[a] == "magic": return [f"other {a} 229 {b} {short(rng.choice([0, 2, 6]))}"]
                    if end[a] == "bow": return [f"send {a} 169 {short(2)}", f"other {a} 171 {b}"]
                    return [f"send {a} 60 {rng.randrange(14):02x}", f"send {b} 60 {rng.randrange(14):02x}"]
                step(fight, 4)
            for s in range(PLAYERS): lines += [f"current {s} 3 1" if s % 2 else f"current {s} 3 80"]
            lines.append("tick 14")
            for a, b in pairs:
                if end[a] == "leaves": lines += [f"back {b} duel{chr(97 + b)}", "tick 2"]
        save("duel", number, lines + ["tick 20"])


KINDS = {f.__name__: f for f in (talk, scenery, boundary, items, combine, apply, present, quests, fight, magic, crowd, trawler, social, wild, work, acts, full_net, duel)}
if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for kind in sys.argv[1:] or [*KINDS, *("free" + kind for kind in KINDS if kind != "acts")]:
        free = kind.startswith("free")
        KINDS[kind.removeprefix("free")](random.Random(kind))
        for old in {*OUT.glob(kind + "-*.txt")} - made: old.unlink()
        print(kind, len(list(OUT.glob(kind + "-*.txt"))), "scripts")
