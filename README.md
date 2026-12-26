# rsc-rust

RuneScape Classic in Rust: the client (revision 204) and the server, with the free and the members' game. It runs in a
browser or as programs, on your own computer. It uses no packages from crates.io.

It is a translation of existing Java, not a rewrite from memory. The original Java runs beside the port and both must
agree: the client on every frame, sound and sent packet, the server on every packet of every tick.

**No game files are included.** Graphics, sounds, maps and definitions come from the projects below, which you fetch
yourself.

## Play

You need git, [rustup](https://rustup.rs) and Python 3. Fetch the originals, at the versions the port was made from:

```
git clone https://github.com/2003scape/mudclient204 reference/mudclient204
git -C reference/mudclient204 checkout 78ffe06711cc22a4fe63ba729020d0d3870c13f9
git clone --filter=blob:none https://github.com/Open-RSC/Core-Framework reference/openrsc
git -C reference/openrsc checkout cad72a88873ecdcec19026888c83f66e123f6f04
```

**In a browser** (needs bash):

```
rustup target add wasm32-wasip1
bash web/build.sh
python3 -m http.server --bind 127.0.0.1 --directory cache/web 8203
```

Then open <http://127.0.0.1:8203>. Client and server both run in the page, and accounts stay in the browser. A new name
logs in with whatever password you type. The finished `cache/web` holds the original game files, so don't put it online.

**In a window** (Windows only): `cargo run --release -p rsc-desktop solo`

**As a server:** `cargo run --release -p rsc-host` reads `cache/host.conf`. The file may be empty; the settings are in
`crates/rsc-host/src/tcp.rs`. It only takes connections from the same computer unless told otherwise.

### Account saves on desktop and server

Each player saves independently. A failed write is retried on the next tick with the player's latest changes.
If a final save fails, the program exits with an error listing the affected account numbers. Look in the configured
accounts folder (normally `cache/accounts` for the server or `cache/solo` for solo play). A file such as
`1.account.recovery` holds the latest snapshot for player 1. Keep it alongside `1.account`. After you fix the storage
problem, restart with the same folder. The server loads the recovery copy first and retries the save automatically.
If it reports that the recovery copy also failed, the latest changes may be lost. Files ending in `.new` can be incomplete.

If `1.account` turns out to be newer than its recovery copy, because an older version of the server ran in between, the
newer one is used and the copy is kept as `1.account.recovery.old1`. The server doesn't start with a damaged recovery
copy, and names the file.

In the browser, the game goes on when a save fails. It shows a warning and tries again until the save works, so keep the
page open until the warning is gone.

## State

What has been compared and what has not is in [PLAN.md](PLAN.md). [LEDGER.md](LEDGER.md) lists how much of the
translated server code the comparisons have run. Code that never ran is only known to compile.

`plugins/custom` and `plugins/retro` of OpenRSC are left out: only the authentic game is ported.

## Where it comes from

| Project | Used for | License |
|---|---|---|
| [Open-RSC/Core-Framework](https://github.com/Open-RSC/Core-Framework) | the server and all its content | AGPL-3.0 |
| [2003scape/mudclient204](https://github.com/2003scape/mudclient204) | the client | none given |
| [2003scape/rsc-server](https://github.com/2003scape/rsc-server) | second opinion on the free content | AGPL-3.0 |
| [2003scape/rsc-data](https://github.com/2003scape/rsc-data) | second opinion on definitions | CC BY-SA 4.0 |
| [2003scape/rsc-config](https://github.com/2003scape/rsc-config) | second opinion on definitions | AGPL-3.0 |

Thanks to everyone who worked on them.

## License

This port is under the [GNU AGPL, version 3](LICENSE), as far as its authors can license it. The client
(`crates/rsc-client`) is translated from a refactored copy of Jagex's own client, which came without a license, and the
quests and dialogue are Jagex's work. The AGPL gives you no rights to those.

RuneScape is a trademark of Jagex Ltd. This project has nothing to do with Jagex and is not endorsed by them.
