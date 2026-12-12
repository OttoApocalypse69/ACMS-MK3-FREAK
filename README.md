# ACMS mk3, in FREAK

A pixel art editor, rebuilt in pure [FREAK](https://github.com/FREAK-lang-dev/Freak-lang)
from the Rust original, [ACMS-MK3](https://github.com/OttoApocalypse69/ACMS-MK3). The goal is
the same program: every feature, every file format, the same look on screen.

It is being built in milestones:

1. **Core**: the document model, undo, tools, inks and the compositor. *In progress.*
2. **Files**: `.acms`, PNG, GIF, Aseprite, CMG, Netpbm, palettes, Tiled and sheet exports.
3. **App**: the window, docking panels, menus, canvas, dialogs, command palette, keymap.
4. **Scripting**: Lua scripts, run by kotodama, a Lua 5.4 interpreter written in FREAK.
5. **Parity and shipping**: screenshot comparison against the Rust build, installers.

The Rust original's tests and golden pictures are the yardstick: each part is ported with
its tests, and they must give the same answers.

## Building

It needs a FREAK toolchain from `main` (0.16.1 or later).

```bash
freak test        # every suite, LLVM backend
freak test --c    # the same on the C backend
```

## How it is put together

FREAK 0.16 (V3.5) shapes cannot hold lists and lists cannot nest, so variable-length data
lives in `acms::heap`: growable int vectors in one shared pool, named by int handles.
Colours are packed into one int as `0xRRGGBBAA`.

## Licence

MIT or Apache-2.0, at your choice, like the original: see [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).
