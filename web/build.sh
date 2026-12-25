#!/bin/bash
# Puts the browser build together in cache/web. It has the originals' files in it, so it stays on this PC:
#   python -m http.server --bind 127.0.0.1 --directory cache/web 8203
set -e
cd "$(dirname "$0")/.."
mkdir -p cache/web
cargo build --release -p rsc-web --target wasm32-wasip1
cargo run -q -p rsc-web --example pack reference/openrsc/server reference/mudclient204/data204 cache/web/files.pack | tail -1
cp target/wasm32-wasip1/release/rsc_web.wasm web/{index.html,page.mjs,program.mjs,server.mjs,java.mjs} cache/web/
