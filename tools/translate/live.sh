#!/bin/bash
# live.sh: surveys the original server, to target/translate. live.sh rust: also translates it, to target/translate/rust.
set -e
cd "$(dirname "$0")/../.."
. oracle/here.sh
root="$(native "$PWD")"
cp="$root/cache/openrsc/out/core$SEP$(libraries)"
mkdir -p target/translate/classes
javac -nowarn -encoding UTF-8 -d target/translate/classes tools/translate/*.java
# The original's settings loader only works from its own folder.
cd reference/openrsc/server
run() { java -Xmx4g -Xss64m -cp "$root/target/translate/classes$SEP$cp" "$1" "$root/reference/openrsc/server" "$root/cache/openrsc/rustclient.conf" "$2"; }
if [ "$1" = rust ]; then run ToRust "$root/target/translate/rust"; else run Live "$root/target/translate"; fi
