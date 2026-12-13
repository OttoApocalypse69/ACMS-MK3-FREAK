#!/usr/bin/env python3
"""Writes src/ui/circle_table.fk from epaint's precomputed_vertices module.

    tools/gen_circle_table.py ~/.cargo/registry/src/*/epaint-0.36.2/src/tessellator.rs
"""
import re
import sys
from pathlib import Path

src = Path(sys.argv[1]).read_text()
body = re.search(r'mod precomputed_vertices \{(.*?)\n\}\n', src, re.S).group(1)
tables = []
for n, cnt, vals in re.findall(r'pub const CIRCLE_(\d+): \[Vec2; (\d+)\] = \[(.*?)\];', body, re.S):
    pts = re.findall(r'vec2\(([-0-9.]+),\s*([-0-9.]+)\)', vals)
    assert len(pts) == int(cnt), (n, len(pts), cnt)
    tables.append((int(n), pts))

lines = [
    "-- acms::circle_table: epaint's precomputed unit circles (CIRCLE_8 .. CIRCLE_128), copied",
    "-- from epaint 0.36.2 tessellator.rs by tools/gen_circle_table.py. Each table has n + 1 points,",
    "-- written as \"x y\" pairs; ct_load parses them once into ct_x / ct_y (as f32 values).",
    "use self::fmath::{f32r}",
    "",
    "pilot mut ct_x: List<num> = [0.0]",
    "pilot mut ct_y: List<num> = [0.0]",
    "pilot mut ct_ready = false",
    "",
    'pilot CT_TEXT = "' + " ".join(f"{x} {y}" for _, pts in tables for x, y in pts) + '"',
    "",
    "-- Where table CIRCLE_n starts in ct_x / ct_y.",
    "task ct_offset(n: int) -> int {",
]
at = 0
for n, pts in tables:
    lines.append(f"    if n == {n} {{ give back {at} }}")
    at += len(pts)
lines += ["    give back -1", "}", "", """task ct_load() -> void {
    if ct_ready { give back }
    ct_x.clear()
    ct_y.clear()
    pilot parts = CT_TEXT.split(" ")
    pilot mut i = 0
    while i + 1 < parts.length() {
        ct_x.push(f32r(parts[i].to_num()))
        ct_y.push(f32r(parts[i + 1].to_num()))
        i = i + 2
    }
    ct_ready = true
}"""]
out = Path(__file__).resolve().parent.parent / "src/ui/circle_table.fk"
out.write_text("\n".join(lines) + "\n")
