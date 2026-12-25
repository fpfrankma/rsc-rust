#!/bin/bash
# Plays one script on the pinned original and writes what it sent: play.sh <script> <output folder>
set -e
. "$(dirname "$0")/../here.sh"
mkdir -p "$2"; script="$(native "$(realpath "$1")")" to="$(native "$(realpath "$2")")"
root="$(native "$(realpath "$(dirname "$0")/../..")")"
cp="$(cd "$root"; libraries)"
name="$(basename "$script" .txt)"
# Every run gets a folder of its own, with an empty database.
run="$root/target/oracle/runs/$name-$$"
mkdir -p "$run/inc/sqlite" "$run/sent"
trap 'cd "$root"; rm -rf "$run"' EXIT
here="$root/target/oracle/server"
cp -r "$here/conf" "$here/connections.conf" "$here/database" "$here/plugins.jar" "$run/"
cp "$root/reference/openrsc/server/inc/sqlite/preservation.db" "$run/inc/sqlite/oracle.db"
members=true
# The first line of a script can ask for a world without the members' part.
if head -1 "$script" | grep -q '^# free'; then members=false; fi
sed "s/db_name: rustclient/db_name: oracle/;s/member_world: true/member_world: $members/" "$root/cache/openrsc/rustclient.conf" > "$run/oracle.conf"
grep -q "member_world: $members" "$run/oracle.conf"
cd "$run"
timeout 900 java -Xmx1g -XX:+UseSerialGC -cp "$here/core$SEP$cp" com.openrsc.server.ServerOracle oracle.conf "$run/sent" "$script" > "$to/$name.log" 2>&1
# Only a run that got to the end leaves anything.
tr -d "\r" < "$run/sent/$name.java.txt" > "$to/$name.java.tmp" && mv "$to/$name.java.tmp" "$to/$name.java.txt"
