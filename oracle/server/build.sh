#!/bin/bash
# Compiles the original server with its clock and dice pinned, to target/oracle/server or the folder named.
set -eo pipefail
cd "$(dirname "$0")/../.."
. oracle/here.sh
from=reference/openrsc/server to=${1:-target/oracle/server}
"$PYTHON" oracle/server/patch.py $from $to
cp oracle/server/ServerOracle.java $to/src/com/openrsc/server/
cp -r $from/conf $from/connections.conf $from/database $to/
mkdir -p $to/core $to/scripts $to/inc/sqlite $to/logs
cp="$(libraries)"
cd $to
find src -name '*.java' > core.txt
find plugins -name '*.java' > scripts.txt
java=(javac -nowarn -Xlint:none -proc:none -encoding UTF-8)
"${java[@]}" -cp "$cp" -d core @core.txt 2>&1 | { grep -v "^Note" || true; }
"${java[@]}" -cp "core$SEP$cp" -d scripts @scripts.txt 2>&1 | { grep -v "^Note" || true; }
jar cf plugins.jar -C scripts com
