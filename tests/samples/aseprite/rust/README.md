What the Rust ACMS mk3 (v0.4.2, 675a5b3) makes of the Aseprite samples one folder up:
`<name>-<frame>.png` is `compositor::compose` of `import_aseprite(<name>.aseprite)` for each
frame, and `built.aseprite` is the file the Rust test `built()` writes (layers, groups, links,
tags and slices the samples do not have). tests/aseprite_test.fk compares the FREAK port
with them.
