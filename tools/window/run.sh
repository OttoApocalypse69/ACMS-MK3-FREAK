#!/bin/sh
# Builds tools/window at -O3 in a scratch copy of the project and runs it.
# FREAK=path/to/freak (default: freak on PATH). Linux with an X display and GL.
# Arguments are files to open, relative to the folder run.sh was started in.
set -e
repo=$(cd "$(dirname "$0")/../.." && pwd)
work=${TMPDIR:-/tmp}/acms-window
rm -rf "$work" && mkdir -p "$work"
cp -r "$repo/src" "$work/src"
sed '/^\[tests\]/,$d; /^readme/d; /^license_file/d' "$repo/hangar.toml" > "$work/hangar.toml"
cp "$repo/tools/window/acms-window.fk" "$work/acms-window.fk"
# A source must be declared by the project to be built in it.
printf '[tests]\nacms_window = "acms-window.fk"\n' >> "$work/hangar.toml"
here=$(pwd)
cd "$work"
NO_COLOR=1 ${FREAK:-freak} build acms-window.fk --opt=3 -o acms-window >/dev/null
cd "$here"
exec "$work/acms-window" "$@"
