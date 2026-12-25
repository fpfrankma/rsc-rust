"""Breaks the code in small ways and checks that the tests notice. Run oracle/run.sh first.

Breaks are made in temporary copies, so the project itself is never touched."""

import json, queue, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIMIT = 60
JOBS = 3
CLIENT = "crates/rsc-client/src/"
GAME = "plays_like"
# File, test, code to replace, replacement.
BREAKS = [
    ("raster.rs", "world", "if start == 0 && zero_first { [0; 2] }", "if false { [0; 2] }"),
    ("raster.rs", "world", "raster.get(at + 1)", "raster.get(at)"),
    ("raster.rs", "world", "step * 8", "step * 4"),
    ("order.rs", "world", "a.index != b.moved_for && ", ""),
    ("order.rs", "world", "b_done = b.met();", "b_done = false;"),
    ("order.rs", "world", "a.points[a.back][0], !left)", "a.points[a.back][0], left)"),
    ("order.rs", "world", "pivot = self.polygon(low as usize).depth", "pivot = self.polygon(high as usize).depth"),
    ("scene.rs", "world", "iter_mut().take(count)", "iter_mut()"),
    ("scene.rs", "world", "SORT_REACH: usize = 100", "SORT_REACH: usize = 60"),
    ("scene.rs", "world", "(top & 1, 2)", "(0, 2)"),
    ("scene.rs", "world", "let left = left + scaled(sprite.pick_offset);", ""),
    ("world.rs", "world", "ROOF_OVERHANG: i32 = 16", "ROOF_OVERHANG: i32 = 15"),
    ("world.rs", "world", "1, 1, ANY | X_BEFORE | Y_BEFORE", "1, 1, ANY"),
    ("world.rs", "world", "if touched { 35 }", "if touched { 34 }"),
    ("world.rs", "world", "let edge = x == 47 &&", "let edge = x == 46 &&"),
    ("model.rs", "world", "target.vertex_ambience[to] =", "let _ ="),
    ("model.rs", "models", "n[2] * 65535", "n[2] * 65536"),
    ("surface.rs", "drawing", "0x40404", "0x40400"),
    ("filter.rs", "chat_filter", "('f', 'p', 'h') => 2,", "('f', 'p', 'h') => 1,"),
    ("filter.rs", "chat_filter", "!holds(harmless_between, pair)", "harmless_between.binary_search(&pair).is_err()"),
    ("filter.rs", "chat_filter", "from - digits > 8", "from - digits > 9"),
    ("game/play.rs", GAME, "MAX_SILENCE: i32 = 1000", "MAX_SILENCE: i32 = 1001"),
    ("game/play.rs", GAME, "IDLE_LIMIT: i32 = 4500", "IDLE_LIMIT: i32 = 4501"),
    ("game/play.rs", GAME, "PING_WAIT: i32 = 250", "PING_WAIT: i32 = 251"),
    ("game/join.rs", GAME, "self.retries = RETRIES", "self.retries = 0"),
    ("game/join.rs", GAME, "if !reconnecting || full", "if true"),
    ("game/packets.rs", GAME, "bits.peek(2)? == 3", "bits.peek(4)? == 15"),
    ("game/deal.rs", GAME, "if duel { 8 } else { 12 }", "12"),
    ("game/shop.rs", GAME, ".max(10)", ".max(11)"),
    ("game/shop.rs", GAME, "let mut slot = 39", "let mut slot = 38"),
    ("game/bank.rs", GAME, "PAGE: usize = 48", "PAGE: usize = 47"),
    ("game/walk.rs", GAME, " && map_x % 5 == 0", ""),
    ("game/menu.rs", GAME, "clone_from(&self.defs.items[self.inventory.slots[index]", "clone_from(&self.defs.items[self.inventory.slots[0]"),
    ("game/view.rs", GAME, "40 + self.random.below(3), 40", "40 + self.random.below(4), 40"),
]




def prepare(copy):
    shutil.copytree(ROOT / "crates", copy / "crates")
    for part in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
        shutil.copy(ROOT / part, copy / part)
    shutil.copytree(ROOT / "reference/mudclient204/data204", copy / "reference/mudclient204/data204")
    unused = shutil.ignore_patterns("classes", "game-src", "game-classes", "*.ppm", "*.scene")
    shutil.copytree(ROOT / "target/oracle", copy / "target/oracle", ignore=unused)


def attempt(copy, change):
    name, test, old, new = change
    file = copy / CLIENT / name
    text = file.read_text(encoding="utf-8")
    if text.count(old) != 1:
        return f"STALE    {name}: {old!r} occurs {text.count(old)} times"
    file.write_text(text.replace(old, new), encoding="utf-8", newline="\n")
    try:
        which = ["--lib"] if test == GAME else ["--test", "oracle"]
        build = subprocess.run(["cargo", "test", "-p", "rsc-client", *which, "--no-run", "--message-format=json"], cwd=copy,
                               capture_output=True, text=True, encoding="utf-8")
        if build.returncode:
            return f"BROKEN   {name}: {old!r} does not compile\n{build.stderr[-600:]}"
        program = [json.loads(line).get("executable") for line in build.stdout.splitlines()]
        program = next(path for path in program if path)
        noticed = subprocess.run([program, test], cwd=copy / "crates/rsc-client", capture_output=True, timeout=LIMIT).returncode
    except subprocess.TimeoutExpired:
        return f"noticed  {name}: {old!r} (never finished)"
    finally:
        file.write_text(text, encoding="utf-8", newline="\n")
    return f"{'noticed ' if noticed else 'MISSED  '} {name}: {old!r}"


def work(copy, left):
    """Takes breaks until none are left. The copy is kept between them, so little has to be built again."""
    prepare(copy)
    results = []
    while True:
        try:
            change = left.get_nowait()
        except queue.Empty:
            return results
        results.append(attempt(copy, change))
        print(results[-1], flush=True)


left = queue.SimpleQueue()
for change in BREAKS:
    left.put(change)
with tempfile.TemporaryDirectory(prefix="rsc-mutate-", ignore_cleanup_errors=True) as folder:
    with ThreadPoolExecutor(JOBS) as pool:
        results = sum(pool.map(lambda job: work(Path(folder) / str(job), left), range(JOBS)), [])
sys.exit(any(not result.startswith("noticed") for result in results))
