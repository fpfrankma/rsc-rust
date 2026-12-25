#!/bin/bash
# Plays all scripts on a build that notes what runs, and writes LEDGER.md and target/cover/never.txt from that (ledger.py).
# MERGE=1 plays nothing, and takes what "COVER=1 diff.sh" noted.
# diff.sh says whether the port does the right thing in what they reach; this says what they reach.
cd "$(dirname "$0")/../.."
. oracle/here.sh
TOOLS=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin
export cover="$(native "$PWD/target/cover")" LLVM_PROFILE_FILE=$NOWHERE
RUSTFLAGS="-C instrument-coverage" cargo build -q -p rsc-content --example serve --target-dir "$cover" || exit 1
export serve=$cover/debug/examples/serve$EXE
one() { timeout 900 "$serve" reference/openrsc/server "$cover/out" "$1" > /dev/null 2>&1 || echo "$1 stopped"; }
export -f one
if [ ! "$MERGE" ]; then
rm -rf "$cover/out" "$cover/runs"; mkdir -p "$cover/out" "$cover/runs"
[ $# = 0 ] && set -- '*'
for want in "$@"; do ls oracle/server/scripts/$want.txt target/oracle/scenes/$want.txt 2>/dev/null; done |
    LLVM_PROFILE_FILE="$cover/runs/%8m.profraw" nice -n ${NICE:-8} xargs -P "${JOBS:-3}" -I{} bash -c 'one {}'
fi
"$TOOLS/llvm-profdata" merge --sparse "$cover"/runs/*.profraw -o "$cover/all.profdata" &&
    "$TOOLS/llvm-cov" export --format=lcov --instr-profile="$cover/all.profdata" "$serve" > "$cover/all.lcov" &&
    "$PYTHON" oracle/server/ledger.py "$cover/all.lcov"
