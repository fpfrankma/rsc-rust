#!/bin/bash
# Plays scripts on both servers and compares all that they send: diff.sh [script name]...
# The scripts are those in scripts/ and what scenes.py wrote; "talk-*" takes all of a kind.
# WASM=1 plays them on the port as it is in a browser, under Node.
# COVER=1 also notes what runs, so that "MERGE=1 cover.sh" need not play them again. It adds to what earlier runs noted.
# The original's side is played once and kept until its script or the original's build changes.
cd "$(dirname "$0")/../.."
. oracle/here.sh
out=target/oracle/out; mkdir -p $out
# A copy, so that the next version can be built meanwhile.
if [ "$WASM" ]; then
    cargo build -q -p rsc-content --example serve --target wasm32-wasip1 || exit 1
    side=wasm copy=target/oracle/serve-$$.wasm; cp target/wasm32-wasip1/debug/examples/serve.wasm $copy
    serve="node --no-warnings --stack-size=30000 web/run.mjs $copy"
elif [ "$COVER" ]; then
    export LLVM_PROFILE_FILE=$NOWHERE
    RUSTFLAGS="-C instrument-coverage" cargo build -q -p rsc-content --example serve --target-dir target/cover || exit 1
    side=rust copy=target/oracle/serve-$$$EXE; cp target/cover/debug/examples/serve$EXE $copy
    export LLVM_PROFILE_FILE="$(native "$PWD")/target/cover/runs/%8m.profraw"
    serve=$copy
else
    cargo build -q -p rsc-content --example serve || exit 1
    side=rust copy=target/oracle/serve-$$$EXE; cp target/debug/examples/serve$EXE $copy
    serve=$copy
fi
trap 'rm -f $copy' EXIT
[ $# = 0 ] && set -- '*'
names=$(for want in "$@"; do ls oracle/server/scripts/$want.txt target/oracle/scenes/$want.txt 2>/dev/null; done | xargs -n1 basename -s .txt)
one() {
    script=oracle/server/scripts/$1.txt; [ -f $script ] || script=target/oracle/scenes/$1.txt
    java=$out/$1.java.txt to=$out/$side rust=$out/$side/$1.rust.txt log=$out/$side/$1.log
    if [ ! -s $java ] || [ $script -nt $java ] || [ target/oracle/server/plugins.jar -nt $java ]; then bash oracle/server/play.sh $script $out || echo "$1: the original stopped, see $out/$1.log"; fi
    rm -f $rust
    timeout ${LIMIT:-400} $serve reference/openrsc/server $to $script > $log 2>&1 || echo "$1: the port stopped, see $log"
    if cmp -s $java $rust; then echo "$1: the same, $(grep -vc '^tick' $java) packets in $(grep -c '^tick' $java) ticks"; else
        echo "$1: DIFFERENT"; diff $java $rust | cut -c1-${WIDTH:-220} | head -${LINES_SHOWN:-12}; head -5 $log | cut -c1-300; fi
}
mkdir -p $out/$side; export -f one; export out serve side
# At a low priority, so that the computer stays usable.
printf '%s\n' $names | nice -n ${NICE:-8} xargs -P ${JOBS:-3} -I{} bash -c 'one {}'
