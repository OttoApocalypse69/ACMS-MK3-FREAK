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
| trap | Many everyday words are keywords and can't name bindings: `max min done got ok check err move copy as in on back me form final result times some new or repeat shape until` | Renamed (`why`, `dup`, `shape_id`, `hi/lo`) | Contextual keywords (only reserved where the grammar needs them), or a diagnostic that says "`copy` is a keyword, pick another name" instead of a parse error far away |
| trap | `"{ x"` inside a string literal starts interpolation | Write `"{\""` or split the string | A documented escape for a literal `{` (`{{`) |
| gap | No float32 arithmetic (egui rounds through f32 everywhere) | `src/ui/fmath.fk` `f32r`: round a `num` to the nearest f32 with Veltkamp splitting, called after every operation to match Rust bit for bit | `float32` as a real value type with f32 arithmetic in both backends |
| gap | No exponent literals (`1e300` fails) | `"inf".to_num()`, `1.0 / zero` | Exponent literals |
| trap | Two modules with the same key in `hangar.toml` (ACMS has `palette` for the colour palette, so the command palette couldn't be `palette` too) fail the build, and module keys are global names | Named it `command_palette` | Module keys scoped by folder (`app::palette`), or a clear duplicate-key diagnostic naming both files |
| trap | `xs = []` on a module-level `List<int>`/`List<bool>` is a type error: the empty literal is taken as `List<word>` | `xs.clear()` instead (`src/app/recovery.fk`); a typed `pilot mut ys: List<int> = []` then `xs = ys` also works | Infer the empty literal from the assignment target |
| gap | No threads in V3.5 (recovery.rs writes autosave copies on a thread of its own so drawing is not held up) | `src/app/recovery.fk` writes them on the UI thread; a round of many big sprites will stall a frame | Threads (std::thread is planned) or an async file write |
| trap | Porting integer-heavy code (skrifa's TrueType interpreter: i32 wrapping, `>>` on negatives, `as u32` casts) needs care: FREAK ints are i64, so overflow never wraps and `/` truncates toward zero like Rust but the wrap-around Rust relies on silently disappears | `w32`/`u32` helpers that mask and sign-extend after every operation that can overflow in Rust (`src/ui/tthint.fk`); asr for floor shifts in `src/ui/glyphraster.fk` | Sized integer types (`i32`, `u32`) with Rust's wrapping ops (`wrapping_add`, `wrapping_mul`) |
| trap | A void task can't `give back f()` even when `f` is void too (common in dispatch tables: `if op == 12 { give back op_x() }`) | Call, then a bare `give back` on the next line (`dispatch` in `src/ui/tthint.fk`) | Allow `give back <void call>` in a void task |
| trap | `zx(z)[i] = v` (indexed assignment through a task that gives back a list reference) is refused: "indexed assignment requires a mutable list binding" | Bind it first: `pilot mut xs = zx(z)` then `xs[i] = v` (lists are references, so it writes through) | Accept indexed assignment on any list-valued expression |

## Standard library

| Kind | What we hit | Workaround here | Upstream change |
|---|---|---|---|
| gap | `std::math` has `sqrt pow sin cos tan floor ceil` only: no `log`, `log10`, `exp`, `atan2`, `round`, `hypot`, and no `abs` for `num` | `log10` written in pure FREAK in `src/egui/drag_value.fk`; `atan2` and friends avoided | Add the libm set (`log log2 log10 exp atan atan2 round trunc hypot`) as runtime calls, like `sqrt` already is |
| wish | `word` has no `index_of`, `to_upper`, `find` methods (std::string has `string_index_of` but nothing for case) | Scan with `substring` against character lists (`ascii_upper` in `src/app/cmdkit.fk`), or scan a `ByteBuffer` | `word.index_of`, `word.to_upper/to_lower` (ASCII at least), `word.split` returning a list |
| trap | `word.substring(start, length)` takes a length, where most languages (and the port's Rust source, `&s[a..b]`) take an end index. Passing an end index silently works whenever it runs past the end, so the bug hides: `sentence()` in `src/app/cmdkit.fk` never capitalised and comma lists split wrong until a ported test caught it | Fixed call sites; ported tests compare exact text | A `word.slice(start, end)` method, and a lint for `substring(i, i + 1)` |
| trap | `word.substring/length` are byte based | Fine for ASCII paths; anything user-facing needs care | Document it next to the methods; add char-based variants |
| gap | `ByteBuffer.write_byte` only appends (before api-11) | Fixed upstream by `byte_at/set_byte` (#470); port uses them | Done |
| trap | `fs` read limit 64 MiB (Rust app allows 256 MB) | `io_read_file` refuses above 64 MiB | A streaming read, or a higher cap for explicit opt-in |
| gap | `List` has `push`, `pop`, `clear` only: no `remove_at`, `insert`, `truncate` | Undo stacks rebuild the list without the entry (`rm_int/rm_bool/rm_num/rm_word` in `src/egui/text_edit.fk`) | `List.remove_at(i)` and `List.insert(i, v)` in the runtime (one memmove each) |
| gap | No char iteration on `word` (bytes only) | Text cursors walk UTF-8 by hand (`char_count`, `byte_of_char`, `chars_of` in `src/egui/text_select.fk`) | `word.chars()` / `word.char_count()` and char-indexed slicing |
| gap | No bulk copy between `ffi` memory and a `ByteBuffer`: clipboard data (PNGs, text) is copied byte by byte with `ffi::read_u8`/`write_u8` (`clip_read_property`, `clip_answer` in `src/gpu/glx.fk`) | Byte loops (fine for sprite-sized PNGs) | `ffi::copy_to_buffer(ptr, n) -> ByteBuffer` and `ffi::copy_from_buffer(ptr, buf)` |
| trap | `use std::time` is refused ("unsupported standard module") although `time::monotonic_ns()` and `time::sleep(ms)` work with no import at all | Call `time::` without a `use` | Accept `use std::time` like `std::math`, or document which std modules are built in |
| trap | File modification times are milliseconds (`fs::stat_checked` + `fs::result_modified_ms`); a file rewritten within the same millisecond looks untouched | The recovery test checks "not written again" by leaving other bytes in the copy's place (`tests/recovery_test.fk`) | Nanosecond times, as Rust's `Metadata::modified` gives |
| gap | No file locks in `std::fs` (recovery.rs holds `File::try_lock` on a per-app lock file so a running app's copies are not taken for a crashed one's) | `flock(2)` through `extern [C, load="libc.so.6"]` in `src/app/recovery.fk`: Linux only | `fs::try_lock` / `fs::unlock` on an open file (flock on Unix, LockFileEx on Windows) |

## Tooling

| Kind | What we hit | Workaround here | Upstream change |
|---|---|---|---|
| trap | `freak test` has no `--opt`; perf work needs `freak build tests/x.fk --opt=3` | Separate O3 build for benchmarks | `freak test --opt=N` |
| trap | Hangar refuses symlinked source paths | Test runner copies `src/` into a scratch project per suite | Allow symlinks that stay inside the project |
| trap | A test stops at the first failed assert per suite | Many small `test_assert` calls with names | Report every failed assert in a suite |
| wish | `test_assert(name, cond)` argument order differs from most frameworks | Remember it | Accept both, or name the parameters in the error |
| gap | No `use a::{x as y}` renaming on import | `src/app/canvas.fk` imports geom's `rect` under its own name and leaves emath's `rect` out | `as` in `use` lists (or qualified calls such as `emath::rect(...)`) |
| gap | No optional/nullable shape results, so a "maybe a popup" result has no shape to hold | `src/egui/popup.fk`: `popup_begin` gives back a bool and keeps the open popup on a module stack (`pp_stack`); `popup_ui()` hands out its Ui; `popup_end` pops it | `maybe<Shape>` that V3.5 can return and test (V4 has it) |

## Performance (measured)

New-sprite screen, 1280×800, LLVM:

| Stage | Time | Note |
|---|---|---|
| App frame (egui port: layout, widgets, dock) | 3.2–3.4 ms | Fine for 120 fps as is |
| Tessellator | ~2 ms | Fine; can shrink with damage tracking |
| Software rasterizer | 530–660 ms | Same at O3. The pure FREAK raster is the parity test oracle, not the display path |

Decision (TeRiRi, 2026-12-13): display goes through OpenGL so ACMS can hit
120 fps at any size; app, UI and tessellator stay FREAK. TeRiRi wants the GL
layer to be FREAK too, and **on Linux it already is**: `src/gpu/gl.fk` and
`src/gpu/glx.fk` call libGL and libX11 through `extern [C, load=...]` with no C
shim (GL 1.1 fixed-function: client arrays + `glDrawElements`, one draw per
clip rect). `src/gpu/gpaint.fk` writes interleaved vertices into `ffi::alloc`
memory. `tests/gpu_test.fk` draws the new-sprite screen this way and matches
the Rust frame: 1023995 of 1024000 pixels within 2 levels.

Frame bench (`tools/framebench/run.sh`, O3, Freak main ece1be4, Mesa llvmpipe
in Xvfb, median of 60 frames, ms):

| Size | UI | Tessellate | Vertex fill | GL calls | GL finish | Total |
|---|---|---|---|---|---|---|
| 1280×800 | 2.97 | 1.39 | 0.28 | 1.62 | 6.74 | 13.5 |
| 1920×1080 | 3.15 | 1.60 | 0.34 | 2.40 | 12.75 | 20.7 |
| 2560×1440 | 3.24 | 1.72 | 0.36 | 2.66 | 22.33 | 30.4 |
| 3840×2160 | 3.29 | 1.82 | 0.38 | 2.33 | 40.60 | 48.5 |

The FREAK side stays around 5 ms at every size (budget 8.33 ms). "GL finish"
is llvmpipe rasterizing on the CPU; a real GPU does that part in well under
a millisecond, so real 120 fps numbers need a machine with a GPU.

| Kind | What we hit | Workaround here | Upstream change |
|---|---|---|---|
| gap | No FFI callbacks, so no Win32 window procedure: the Windows GL path can't be pure FREAK | Linux first (X11 needs no callback); Windows waits | Callbacks in `extern`, or a runtime window that hands out an HWND + event queue |
| gap | No calling a C function pointer, so GL above 1.1 (`glXGetProcAddress`, VBOs, shaders) is out of reach | GL 1.1 client arrays only (`src/gpu/gl.fk`) | `extern` call through a pointer value |
| gap | `ByteBuffer` bytes can't be passed to C without a copy | Vertices written straight into `ffi::alloc` memory with `ffi::write_f32/u32` (`gp_fill`) | `ByteBuffer.raw_pointer()` valid until the next resize |
| trap | `freak build x.fk` refuses a file the project doesn't declare ("selected source is not declared") | Bench script adds a `[tests]` entry to a scratch copy (`tools/framebench/run.sh`) | Allow building any file under the project root |
| gap | A `num` only turns into text with 10 significant digits (`%.10g`), and there is no way to ask for more: shortest round-trip text (what serde/ryu and JS print) can't be written | `exact_decimals` in `src/egui/dock_json.fk` works out the decimals exactly from the binary value (frac doubled to an integer, then long division), then tries 1, 2, 3... decimals until `to_num` gives the same number back | `num.to_word()` giving the shortest round-trip text, or a `format(num, decimals)` builtin backed by a correct printf |
| trap | Runtime list calls dominate the UI frame under callgrind: `array_push` 12.6%, `get_at` 12.0%, `retain` 9.2%, `release` 7.2% | None yet; callers not attributed yet | #491 skips retain/release only for `ident[plain scalar]`, but `get_at` itself is still a runtime call. Inline plain-element `get_at`/`set_at` in the emitters; `push` fast path is #503 (open) |
| trap | Every shape field read is a runtime call (`freak_v3_shape_get` -> handle lookup, index check, "uninitialized field" check), and every shape value is a refcounted heap object (`shape_new`/`shape_init`/`destroy` + `calloc`/`free`). In `tools/largebench` (512 x 512, 20 layers) `shape_get` alone is 18.7% of all instructions, `shape_init` 6.1%, `destroy` 4.7%, malloc/free ~13%; a UI frame is ~5 ms where Rust's is 0.55 ms | Hot loops read fields into locals once (`paint_pass` in `src/core/compositor.fk`); small records are heap vectors, not shapes | Shapes of plain fields lowered to stack/inline structs with direct loads (V4's native shapes), or at least an inlined field read with checks hoisted out of loops |
| trap | One shared pool for every vector (`src/core/heap.fk`, because lists can't nest) means freed blocks are garbage until a compaction copies every live slot: with a large document that was a 260 ms pause about once a second of drawing | Freed blocks kept on size-class free lists and reused (`fb_*` in `heap.fk`); texture updates copy in place (`tx_set_region`) so drawing makes no big garbage | `List<List<int>>` (each picture its own list, freed on its own), or a raw byte/int buffer type the program can allocate and free |

Earlier traps already fixed upstream because of this kind of work: V3.5 list
access did retain + get + release per `xs[i]` (Freak-lang #491, merged).
`List.push` fast path is Freak-lang #503 (open as of 2026-12-13).

## How to add to this file

When the port hits something new, add a row: kind, what happened (with the
smallest code that shows it), the workaround and where it lives, and the
upstream change that would remove it. When an upstream change lands, move the
row to "fixed upstream" with the PR number instead of deleting it.
