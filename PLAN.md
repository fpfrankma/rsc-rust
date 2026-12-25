# rsc-rust: RuneScape Classic in Rust

Scope: all three parts.

1. **Client**, revision 204.
2. **Free-to-play server**, all F2P quests and skills.
3. **Members server**, the authentic members content.

## Rules

- Jagex's cache, art, sound and maps stay in `reference/` and `cache/`, which git ignores. Never commit or ship them.
- The client only connects to a server on the same computer.
- OpenRSC and rsc-server are AGPL-3.0, so this port is AGPL-3.0. mudclient204 has no license and is refactored Jagex
  code.
- Authentic behavior only. OpenRSC's `plugins/custom` is out of scope.

## References (`reference/`, pinned)

| Repo | Commit | Used for |
|---|---|---|
| 2003scape/mudclient204 | 78ffe06 | client source, 20.5k lines; also the client oracle |
| Open-RSC/Core-Framework | cad72a8 | server engine, 101k lines; authentic plugins, 109k lines; also the server oracle |
| 2003scape/rsc-server | eb4501c | second opinion on F2P content, 28.7k lines |
| 2003scape/rsc-data, rsc-config | 5280039, e556dd2 | spawn, drop and definition data |

## Crates

| Crate | Job |
|---|---|
| `rsc-cache` | archive format, bzip decoder, definitions, sprites, models, landscape |
| `rsc-proto` | buffers, ISAAC, RSA login block, framing, opcodes. Shared by both sides |
| `rsc-client` | software renderer, scene, world, UI, game state. Knows nothing about windows |
| `rsc-host` | runs the server for whoever moves the bytes: logins, ciphers, accounts. Also a program with sockets and files |
| `rsc-desktop` | the client in a window with sound (Windows, no outside packages). `solo` brings its own server |
| `rsc-web` | the client and the server for a browser, one instance for each. The page is in `web/` |
| `rsc-java` | what translated code needs from Java: shared objects, strings, collections, exceptions |
| `rsc-server` | the engine. Translated, except what `Live.NATIVE` names: network, tick loop, saving, data loading, script scheduling |
| `rsc-content` | quests, NPCs, skills, minigames. All translated |

## How the server is ported

About 100k lines of the original are live with authentic settings and client 203. `tools/translate` ports them:

- `Live.java` finds the live code with the Java compiler's typed syntax tree, settings and client version filled in.
  `tools/translate/live.sh` writes the survey, and the live source without dead branches (`target/translate/src`,
  the easiest way to read the original).
- `ToRust.java` turns that into Rust. A Java class becomes a handle to a shared object, everything that can reach
  `delay` becomes async, and each script runs as a future that the tick loop polls.
- Classes in `Live.NATIVE` are not translated. The port has its own version of those, written by hand.
- `install.sh` translates and puts the result into the crates. Never edit those files. `audit.py` then looks for texts
  and calls that the translation lost. What it still lists is logs, locks, custom content and code that never runs.
- `oracle/server` pins the original's clock, dice and hash orders (`patch.py`), plays a script of player actions tick
  by tick, and writes down every packet it sends. `play.sh <script> <folder>` runs one. The Rust server must send the
  same. The original repeats itself exactly this way (checked by running it twice).
- `diff.sh [script]...` plays scripts on both and compares. Those are the ones in `oracle/server/scripts` and what
  `scenes.py` writes: every npc, scenery, item, spell, quest and fight, in a members' world and in a free one, and the
  fishing trawler (`full_net`: crews that bring it home), duels, friends and messages, broken packets, and every trade
  step by step (`work`). `acts` are hand-made jobs for places that nothing else reached; `acts.txt` explains how to
  write one.
- `explore.py <minutes> [free]` looks for situations that nobody thought of. It tries random ones on the port, made from
  what the scripts mention near a line that has never run, and keeps those that reach something new or go wrong. They
  become scripts called `found-*` and `freefound-*` for `diff.sh`. They are not in the repository. `aim.py` reads what
  has to be true for a line to run, and `explore.py` uses that.
- `cover.sh` plays them on a build that notes what runs, and writes `LEDGER.md`. With `COVER=1`, `diff.sh` notes it
  too, and `MERGE=1 cover.sh` writes the ledger from that without playing.
- `unreached.py` lists the code that never ran, and why where it can tell.
- The original has a race between threads, so once in a while it differs from itself. If a script differs, play the
  original's side again up to three times before looking for the fault in the port.
- What `plugins/custom`, `plugins/retro` and the command scripts do is left out of both sides.

## How to play

- Alone: `cargo run --release -p rsc-desktop solo`. New names log in with the password they want.
- With a server: `cargo run --release -p rsc-host` (settings in `cache/host.conf`), then `rsc-desktop` with the
  `client.conf` it writes.
- In a browser: `bash web/build.sh`, then the server it names. Client and server both run in the page, and accounts stay
  in the browser. Rust cannot catch exceptions in WebAssembly yet, so JavaScript does it (`crates/rsc-java/src/error.rs`).

## How each part is checked

The original Java runs beside the Rust and both must agree. Nothing counts as done because it compiles.

- **Cache:** every archive entry unpacked by both, byte for byte.
- **Renderer:** same scene and camera in both, pixel for pixel.
- **Client:** plays random games beside the original: same input, same packets, and every frame, sound and sent packet
  must be identical. Also logs into a local OpenRSC server, walks, talks, fights, trades and banks.
- `oracle/run.sh` runs all of it, `GAMES=1-128 oracle/run.sh` with more games. `oracle/mutate.py` breaks the code on
  purpose and checks that the tests notice.
- **Server engine and content:** scripted and random play on both servers, every packet of every tick compared. A ledger
  shows which scripts those runs reached.

## Order

- [x] M1 cache and definitions match the Java (everything the client reads)
- [x] M2 renderer matches the Java
- [x] M3 client logs into local OpenRSC (the go/no-go test)
- [x] M4 client complete: `cargo run --release -p rsc-desktop` (settings in `cache/client.conf`)
- [x] M5 server engine: login, movement, combat, items, banking, shops, saving
- [x] M6 F2P skills, NPCs and quests
- [x] M7 members skills, NPCs, minigames and quests
- [x] M8 browser build and single-program solo mode (see below for what was not looked at)
- [ ] M9 assembly port, for fun. Starts only when M1 to M8 are all done. It must pass the same
  comparisons against the Java originals as the Rust port.

## State on 2026-12-25

- All 1,035 scripts give the same on both servers, every packet of every tick: 536 written ones and 499 that
  `explore.py` found. No difference is known.
- They run 84% of the lines of `rsc-content` and 79% of `rsc-server` (`LEDGER.md`). **The rest has never been compared.**
  For about 3,500 of those lines `unreached.py` finds why they can't run: nothing calls them, or they are for custom
  items and clients or for staff. About 13,600 lines are left without such a reason. Many of them look out of a player's
  reach too (bank pins, other client versions, unplaced agility shortcuts), but that is not shown line by line.
- The client matches the original client in 8 random games, and all tests and lints pass.
- As WebAssembly only four scripts were compared (`work-000`, `acts-009`, `social-000`, `duel-000`), all the same. One
  real game was played in the browser: a new account, walking, talking, chat, logging out and in again.
- Not looked at: the desktop program's window, which needs Windows. `solo` has only been tested by its unit test.
