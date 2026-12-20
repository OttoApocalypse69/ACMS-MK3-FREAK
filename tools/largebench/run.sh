#!/bin/sh
# Builds tools/largebench at -O3 in a scratch copy of the project and runs it.
# FREAK=path/to/freak (default: freak on PATH). No display needed.
set -e
repo=$(cd "$(dirname "$0")/../.." && pwd)
work=${TMPDIR:-/tmp}/acms-largebench
rm -rf "$work" && mkdir -p "$work"
cp -r "$repo/src" "$work/src"
mkdir -p "$work/tests" && cp -r "$repo/tests/samples" "$work/tests/samples"
sed '/^\[tests\]/,$d; /^readme/d; /^license_file/d' "$repo/hangar.toml" > "$work/hangar.toml"
cp "$repo/tools/largebench/largebench.fk" "$work/largebench.fk"
# A source must be declared by the project to be built in it.
printf '[tests]\nlargebench = "largebench.fk"\n' >> "$work/hangar.toml"
cd "$work"
NO_COLOR=1 ${FREAK:-freak} build largebench.fk --opt=3 -o largebench >/dev/null
./largebench
