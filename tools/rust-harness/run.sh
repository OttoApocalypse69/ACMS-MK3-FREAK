#!/bin/sh
# Runs shot.rs inside a checkout of the Rust ACMS mk3 (v0.4.2) and puts it back afterwards.
#   tools/rust-harness/run.sh /path/to/acms-mk3
# SHOT_SCENE=start|doc picks the scene, SHOT_OUT the output folder (default /tmp/rust-shot),
# SHOT_PASSES the pass count (120), SHOT_EVENTS scripted input (see shot.rs), SHOT_UI_SCALE
# the interface size (1.0).
# Output: $SHOT_OUT/{shapes.txt,shapes.lines,galleys.lines,prims.lines,tex-*.png,soft.png,soft8.png}. soft8.png follows llvmpipe
# (8-bit fixed-point blending), which is what the Rust app shows under Xvfb.
set -e
ref=${1:?usage: run.sh /path/to/acms-mk3}
here=$(cd "$(dirname "$0")" && pwd)
app="$ref/crates/acms-app/src/app.rs"
cd "$ref"
git diff --quiet -- "$app" || { echo "run.sh: $app has local changes" >&2; exit 1; }
trap 'git -C "$ref" checkout -q -- "$app"' EXIT
cat "$here/shot.rs" >> "$app"
cargo test -q -p acms-app --release --bin acms-app dump_shot -- --nocapture
