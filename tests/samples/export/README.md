# Export samples from the Rust build

Written by ACMS mk3 v0.4.2 (675a5b3) with a temporary test appended to
`crates/acms-io/src/export.rs` (`dump_export_samples`), then removed again.
`tests/export_test.fk` builds the same sprites and compares its output byte for byte.

- `anim.gif`: `animated_sprite()`, frames 0-3, scale 1
- `walk.gif`: the Walk tag played pingpong (1 2 3 2), scale 3
- `drawn.gif`: `drawn_sprite()` with a 3 ms frame (rounded up to 1/100 s)
- `grad.gif`, `grad-small.gif`: more than 256 colours (NeuQuant), 96 × 64 at scale 1 and
  32 × 16 at scale 2; column 0 transparent, column 1 half transparent
- `noise.gif`: 200 × 150 with 200 colours, long enough for the LZW dictionary to start over
- `timelapse.gif`: three dots on a 6 × 4 sprite, the last undone; scale 2, 80 ms steps, 1500 ms hold
- `hero.json`, `hero-plain.json`, `level.json`, `sheet.json`: sheet metadata
- `layouts.txt`: where each layout places frames 0 1 2 3 2 1 0 (size, then per frame its
  place and source rectangle)
