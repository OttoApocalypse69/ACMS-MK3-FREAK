# What porting ACMS-MK3 teaches FREAK

This file collects what the ACMS-MK3 port (Rust/egui pixel editor rewritten in
pure FREAK V3.5) ran into. It is written so the FREAK compiler, std and
packages can evolve from it: each entry says what was missing or slow, what
the port does instead, and what change upstream would remove the workaround.

Toolchain: Freak-lang main 7713b5b (0.16.1-dev, runtime API 11), LLVM and C
backends. Every entry below was hit in real code in this repo; file names
point at the workaround.

Status words: **gap** (the language/std can't express it), **trap** (it works
but is slow or surprising), **wish** (an API that would make code clearer).

## Language

| Kind | What we hit | Workaround here | Upstream change that removes it |
|---|---|---|---|
| gap | Shapes can't hold a `List`, no nested lists, no `Map` | `src/core/heap.fk`: int vectors by handle (`hp_*`, refcounted); records are heap vectors with `*_SLOT` constants; one int hash table `ht_*` for every lookup in `src/ui/font.fk` | `List` fields in shapes and `List<List<T>>` in V3.5 (V4 has both) |
| gap | No closures or task values | Commands carry an action code and an enabled code, dispatched by `when`-free if-chains (`src/app/commands.fk`); egui's `ui.horizontal(|ui| ...)` became begin/end pairs (`ui_scope_begin/end`, `dock_begin; while dock_next(u) {...}`) | Task values or closures in V3.5, even non-capturing ones (`task` pointers) would remove most dispatch tables |
| gap | No tuple returns | Second and third results go to module globals (`au_w/au_h`, `ae_rect`, `sl_value`, `tf_last`, `ao_dy`) | Tuple returns, or out-params on shapes |
| gap | No `break` | Loop flags | `break` / `continue` in V3.5 loops |
| gap | No qualified calls like `self::mod::f()` | Import each name | Qualified calls |
| trap | Many everyday words are keywords and can't name bindings: `max min done got ok check err move copy as in on back me form final result times some new or repeat shape` | Renamed (`why`, `dup`, `shape_id`, `hi/lo`) | Contextual keywords (only reserved where the grammar needs them), or a diagnostic that says "`copy` is a keyword, pick another name" instead of a parse error far away |
| trap | `"{ x"` inside a string literal starts interpolation | Write `"{\""` or split the string | A documented escape for a literal `{` (`{{`) |
| gap | No float32 arithmetic (egui rounds through f32 everywhere) | `src/ui/fmath.fk` `f32r`: round a `num` to the nearest f32 with Veltkamp splitting, called after every operation to match Rust bit for bit | `float32` as a real value type with f32 arithmetic in both backends |
| gap | No exponent literals (`1e300` fails) | `"inf".to_num()`, `1.0 / zero` | Exponent literals |

## Standard library

| Kind | What we hit | Workaround here | Upstream change |
|---|---|---|---|
| gap | `std::math` has `sqrt pow sin cos tan floor ceil` only: no `log`, `log10`, `exp`, `atan2`, `round`, `hypot` | `log10` written in pure FREAK in `src/egui/drag_value.fk`; `atan2` and friends avoided | Add the libm set (`log log2 log10 exp atan atan2 round trunc hypot`) as runtime calls, like `sqrt` already is |
| wish | `word` has no `index_of`, `to_upper`, `find` methods (std::string has `string_index_of` but nothing for case) | Scan with `substring` against character lists (`ascii_upper` in `src/app/cmdkit.fk`), or scan a `ByteBuffer` | `word.index_of`, `word.to_upper/to_lower` (ASCII at least), `word.split` returning a list |
| trap | `word.substring(start, length)` takes a length, where most languages (and the port's Rust source, `&s[a..b]`) take an end index. Passing an end index silently works whenever it runs past the end, so the bug hides: `sentence()` in `src/app/cmdkit.fk` never capitalised and comma lists split wrong until a ported test caught it | Fixed call sites; ported tests compare exact text | A `word.slice(start, end)` method, and a lint for `substring(i, i + 1)` |
| trap | `word.substring/length` are byte based | Fine for ASCII paths; anything user-facing needs care | Document it next to the methods; add char-based variants |
| gap | `ByteBuffer.write_byte` only appends (before api-11) | Fixed upstream by `byte_at/set_byte` (#470); port uses them | Done |
| trap | `fs` read limit 64 MiB (Rust app allows 256 MB) | `io_read_file` refuses above 64 MiB | A streaming read, or a higher cap for explicit opt-in |
| wish | No file modification time in `fs` | Not needed yet; any "newer than" check (autosave, recovery) will want it | `fs::modified_ms` (Freak-lang #439 added `result_changed_ms`; a plain mtime helper would cover apps) |

## Tooling

| Kind | What we hit | Workaround here | Upstream change |
|---|---|---|---|
| trap | `freak test` has no `--opt`; perf work needs `freak build tests/x.fk --opt=3` | Separate O3 build for benchmarks | `freak test --opt=N` |
| trap | Hangar refuses symlinked source paths | Test runner copies `src/` into a scratch project per suite | Allow symlinks that stay inside the project |
| trap | A test stops at the first failed assert per suite | Many small `test_assert` calls with names | Report every failed assert in a suite |
| wish | `test_assert(name, cond)` argument order differs from most frameworks | Remember it | Accept both, or name the parameters in the error |

## Performance (measured)

New-sprite screen, 1280×800, LLVM:

| Stage | Time | Note |
|---|---|---|
| App frame (egui port: layout, widgets, dock) | 3.2–3.4 ms | Fine for 120 fps as is |
| Tessellator | ~2 ms | Fine; can shrink with damage tracking |
| Software rasterizer | 530–660 ms | Same at O3. The pure FREAK raster is the parity test oracle, not the display path |

Decision (TeRiRi, 2026-12-13): display goes through a small OpenGL layer over
FFI so ACMS can hit 120 fps at any size; app, UI and tessellator stay FREAK.
**TeRiRi wants that GL layer to become FREAK too.** What that needs upstream:

- `extern` calls into `libGL`/`opengl32` straight from FREAK (works today for
  plain C functions) plus GL function pointers from `glXGetProcAddress` /
  `wglGetProcAddress`, which needs calling a C function pointer from FREAK.
- Passing a `ByteBuffer`'s bytes (vertex and index arrays) as a raw pointer to
  an extern call without copying.
- A window/context backend in the runtime or cockpit (Sortie's `ui_x11.c` is
  the model) that hands out a GL context.

Earlier traps already fixed upstream because of this kind of work: V3.5 list
access did retain + get + release per `xs[i]` (Freak-lang #491), and
`List.push` had no fast path (#503).

## How to add to this file

When the port hits something new, add a row: kind, what happened (with the
smallest code that shows it), the workaround and where it lives, and the
upstream change that would remove it. When an upstream change lands, move the
row to "fixed upstream" with the PR number instead of deleting it.
