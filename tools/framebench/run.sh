#!/bin/sh
# Builds tools/framebench at -O3 in a scratch copy of the project and runs it.
# FREAK=path/to/freak (default: freak on PATH). Needs DISPLAY with GL.
set -e
repo=$(cd "$(dirname "$0")/../.." && pwd)
work=${TMPDIR:-/tmp}/acms-framebench
rm -rf "$work" && mkdir -p "$work"
cp -r "$repo/src" "$work/src"
mkdir -p "$work/tests" && cp -r "$repo/tests/samples" "$work/tests/samples"
sed '/^\[tests\]/,$d; /^readme/d; /^license_file/d' "$repo/hangar.toml" > "$work/hangar.toml"
cp "$repo/tools/framebench/framebench.fk" "$work/framebench.fk"
# A source must be declared by the project to be built in it.
printf '[tests]\nframebench = "framebench.fk"\n' >> "$work/hangar.toml"
cd "$work"
NO_COLOR=1 ${FREAK:-freak} build framebench.fk --opt=3 -o framebench >/dev/null
./framebench
