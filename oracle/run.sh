#!/bin/bash
# Rebuilds the oracle dumps from the original Java client, then runs every test against them.
# GAMES=1-128 plays more games than the usual eight.
set -e
export GAMES="${GAMES:-1-8}"
cd "$(dirname "$0")/.."
. oracle/here.sh
cache=reference/mudclient204/data204
classes=target/oracle/classes
javac -nowarn -Xlint:none -encoding UTF-8 -d $classes -sourcepath reference/mudclient204/src oracle/*.java & build=$!
"$PYTHON" -I oracle/patch.py reference/mudclient204/src target/oracle/game-src
javac -nowarn -Xlint:none -encoding UTF-8 -d target/oracle/game-classes -sourcepath target/oracle/game-src oracle/game/*.java
wait $build
# Never more than JOBS at once, one kind of work after the other, so that the computer stays usable.
JOBS="${JOBS:-3}"
printf '%s\n' "-cp $classes Oracle $cache target/oracle members" "-cp $classes Oracle $cache target/oracle free" \
    "-Djava.awt.headless=true --add-opens java.base/java.lang=ALL-UNNAMED -cp $classes RenderOracle $cache target/oracle" \
    "-cp $classes ProtoOracle target/oracle" "-cp $classes FilterOracle $cache target/oracle" | nice -n 8 xargs -P "$JOBS" -L1 java
mkdir -p target/oracle/games
(
    # It looks for its cache in the current folder.
    cd reference/mudclient204
    seq "${GAMES%-*}" "${GAMES#*-}" | nice -n 8 xargs -P "$JOBS" -I{} java -Xmx700m -XX:TieredStopAtLevel=1 --add-opens java.base/java.lang=ALL-UNNAMED \
        -cp ../../target/oracle/game-classes GameOracle ../../target/oracle/games {} 1500
)
RUST_TEST_THREADS="$JOBS" nice -n 8 cargo test --workspace "$@"
