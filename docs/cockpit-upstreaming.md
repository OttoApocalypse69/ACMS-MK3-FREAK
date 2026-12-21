# Upstreaming the ACMS UI stack into cockpit

TeRiRi's standing ask (2026-12-13): everything ACMS ports from egui goes into
**cockpit** for its next release. This file is the running list of those pieces, with
where they live here, what still ties them to ACMS, and how they land in cockpit.
Nothing here is published; a cockpit release needs TeRiRi's go.

Cockpit today (0.4.0, `Freak-lang/packages/cockpit`, ~3.6k lines) is a procedural
immediate-mode layer over the runtime's `std::ui` window and draw calls. The ACMS stack
is a second, much larger engine: a faithful egui 0.36 + epaint + egui_dock port in pure
FREAK (~15k lines) that draws through its own tessellator to a software rasterizer or
to OpenGL. Its pixels and shapes are checked against Rust egui pass by pass.

## The pieces

| Layer | ACMS files | egui source | State | ACMS ties to cut |
|---|---|---|---|---|
| f32 maths | `src/ui/fmath.fk`, `src/egui/emath.fk` | emath | done | none |
| Shapes + paint records | `src/ui/shapes.fk`, `src/ui/mesh.fk`, `src/ui/circle_table.fk` | epaint shapes/mesh | done | none |
| Tessellator | `src/ui/tess.fk` | epaint tessellator | done, vertex-exact | none |
| Texture atlas | `src/ui/atlas.fk`, `src/egui/textures.fk` | epaint TextureAtlas | done | none |
| Fonts + text layout | `src/ui/font.fk`, `src/ui/text.fk`, `src/ui/fontdata.fk`, `tools/font-baker` | epaint text, harfrust | done for baked fonts and sizes | font data is baked for egui's default fonts; needs a "bake your fonts" path |
| Glyphs at any size | `src/ui/glyphraster.fk` (glyf outlines, 26.6 scaling, FreeType path style, vello flattening + exact-area fill), `src/ui/tthint.fk` (TrueType bytecode interpreter), FD_GLYF/FD_HINT from `tools/font-baker` | skrifa 0.44 glyf scaler + hinter (FreeType v40), vello_cpu fill as epaint drives it | done 2026-12-20: every check raster of the baker matches epaint (2496 unhinted, 2442 hinted); new sprite screen at UI scale 1.5 = Rust shape for shape | emoji faces (no instructions) are auto-hinted by skrifa: autohinter not ported, they come out unhinted; outlines are baked for egui's default fonts only |
| Zoom factor / pixels per point | `ctx_set_zoom_factor`, `ctx_zoom`, `in_ppp` in `src/egui/context.fk`; `gw_ppp` in `src/gpu/glx.fk` | egui Context::set_zoom_factor, begin_pass screen rect scaling; egui-winit points = pixels / ppp | done 2026-12-20 | native pixels per point (HiDPI scale of the monitor) is fixed at 1: the X11 window does not read Xft.dpi yet |
| Software rasterizer | `src/ui/raster.fk` | (llvmpipe model) | done, test oracle | none |
| OpenGL backend (Linux) | `src/gpu/gl.fk`, `src/gpu/glx.fk`, `src/gpu/gpaint.fk` | eframe/glow | done, pure FREAK extern | X11 only; Windows needs FFI callbacks (WndProc) |
| Input | `src/egui/input.fk` (+ `tools/gen_keys.py` for keys and Key::from_name aliases) | egui input_state, PointerState, Key::from_name | done (aliases like "ArrowDown" 2026-12-19) | none |
| Context, ids, memory, layers, hit test, interaction | `src/egui/context.fk` | egui context, memory, hit_test, interaction | done | none |
| Keyboard focus | `src/egui/context.fk` (Focus section) | egui memory Focus | done 2026-12-13 | none |
| Ui, layout, Painter, Response | `src/egui/ui.fk` | egui ui, layout, painter, response | done | none |
| Style + visuals | `src/egui/style.fk` | egui style | done | `tokens`/`THEME_*` and `theme_style` are ACMS theme.rs: move to the app |
| Widgets | `src/egui/widgets.fk` (label, button, checkbox, separator, atoms), `slider.fk`, `drag_value.fk`, `combo_box.fk`, `color_picker.fk`, `ecolor.fk` | egui widgets | done (DragValue edit mode and ComboBox popup 2026-12-14; labels that wrap on from the previous widget in horizontal_wrapped, `response_union`, `selectable_label_w` 2026-12-20) | none |
| Text editing | `src/egui/text_select.fk`, `src/egui/text_edit.fk` | egui text_selection, TextEdit, Undoer | done 2026-12-13; hint text 2026-12-19; Copy/Cut/Paste events 2026-12-19 (no IME yet) | none |
| Clipboard + viewport commands | `src/egui/input.fk` (EV_COPY/CUT/PASTE/CLOSE, `ctx_copy_text` -> `out_copy`, `out_close`/`out_cancel_close`), `src/gpu/glx.fk` (X11 CLIPBOARD owner and reader: text targets, image/png, INCR reads) | egui Event::Copy/Cut/Paste, OutputCommand::CopyText, ViewportCommand::Close/CancelClose; egui-winit clipboard keys; arboard | done 2026-12-20 (live-checked with xclip both ways) | no INCR when serving big data, no hand-off to a clipboard manager on exit |
| Scroll to a widget | `src/egui/scroll.fk` (offset targets + eased animation), `response_scroll_to_me` in `src/egui/ui.fk`, pass state in `src/egui/context.fk` | egui Response::scroll_to_me, ScrollArea scroll_target/ScrollAnimation | done 2026-12-19 (command palette list matches Rust) | none |
| Repaint requests | `ctx_request_repaint_after` -> `out_repaint_after` in `src/egui/input.fk` (minimum of the pass's requests, -1 = none) | egui Context::request_repaint_after, ViewportOutput::repaint_delay | done 2026-12-20 (playback and marching ants ask for their next frame) | the window loop in `tools/window/acms-window.fk` still redraws every frame: cockpit's run loop should sleep until the delay |
| Dashed lines | `dashed_segment` in `src/app/canvas.fk` | epaint Shape::dashed_line / dashes_from_line (dash, gap, offset) | done 2026-12-20 (marching ants match Rust shape for shape) | lives in the canvas: move it to `src/ui/shapes.fk` as a general shape helper |
| Dropped files | `raw_dropped_file` / `in_dropped` in `src/egui/input.fk`; XDND v5 drop target (enter/position/status/drop/finished, text/uri-list, file:// percent-decoding) in `src/gpu/glx.fk` | egui RawInput::dropped_files; winit's X11 drag and drop | done 2026-12-20 (live-checked with a scripted XDND source) | no hovered_files yet (winit's HoveredFile while dragging) |
| Window properties | `gw_set_app_id`, `gw_set_min_size`, `gw_set_icon` in `src/gpu/glx.fk` | ViewportBuilder::with_app_id / with_min_inner_size / with_icon (WM_CLASS, WM_NORMAL_HINTS, _NET_WM_ICON) | done 2026-12-20 (checked with xprop) | none; the icon pixels come in as 0xAARRGGBB ints |
| Containers | `src/egui/containers.fk` (Frame, panels, menu bar), `scroll.fk` (ScrollArea) | egui containers | done | none |
| Areas, popups, tooltips | `src/egui/popup.fk` (+ Memory's open popup in `context.fk`) | egui Area, Popup (memory open state, close on click/Escape), Tooltip, MenuState | done | none |
| Modal, modal layers, pass discarding | `src/egui/popup.fk` (Modal, Area anchors, `modal_begin_at` = Modal::area with any anchor), `src/egui/context.fk` (set_modal_layer, allows_interaction, request_discard, ctx_another_pass) | egui Modal, Memory top modal layer, Context::request_discard / run's pass loop | done 2026-12-14 (New Sprite dialog matches Rust shape for shape) | the app's frame task has to loop `while ctx_another_pass()`: cockpit's run loop should own that |
| Grid | `src/egui/grid.fk` (Grid::show), GridLayout hooks in `src/egui/ui.fk` | egui grid.rs, Placer | done 2026-12-14 (striped rows; no custom row colours, no min_col_width/spacing options yet) | none |
| Colour edit button | `src/egui/color_picker.fk` (color_button, color_edit_button_hsva / _srgba_unmultiplied, colour cache) | egui color_picker.rs color_edit_button_*, FixedCache<Rgba, Hsva> | done 2026-12-14 (popup picker; no Linear toggle or copy button yet) | none |
| Font atlas rebuild on theme change | `fn_begin_pass` in `src/ui/font.fk`, `style_text_transfer` in `src/egui/style.fk` | epaint Fonts::begin_pass (new atlas when the text colour transfer function changes) | done 2026-12-14 (no rebuild when the atlas is 80% full yet) | the app calls fn_begin_pass with its root style each pass |
| Menus | `src/egui/menu.fk` (+ menu bar in `containers.fk`) | egui MenuBar, MenuButton, SubMenuButton/SubMenu | done 2026-12-14 (default MenuConfig only) | none; ACMS's menu lists live in `src/app/menus.fk` |
| Dock | `src/egui/dock.fk`, `src/egui/dock_json.fk` | egui_dock 0.21 (DockState, Tree::split/remove_leaf, DockArea, serde JSON) | done for ACMS layouts; find/remove tab and save/load as egui_dock's JSON 2026-12-14 (checked byte for byte against Rust dumps) | tab names come in as a list; `exact_decimals`/`json_float_text` in `dock_json.fk` are general JSON helpers that belong next to acms::json |
| Shape compare / test harness | `src/app/shapecmp.fk`, `src/app/inputscript.fk`, `tools/rust-harness` | | done | `app_frame` driver: make it take any frame task |

## How it lands in cockpit

1. **Separate first, in ACMS.** Move the ACMS theme out of `style.fk`, and make the
   shape-compare driver generic. Then `src/ui`, `src/egui` and `src/gpu` import nothing
   from `src/app` or `src/core` (true today except the theme).
2. **One new cockpit layer, not a rewrite of the old one.** Ship the stack as cockpit's
   "flight deck" engine next to the existing procedural API: `cockpit::deck::*` (egui
   core + widgets + dock), `cockpit::paint::*` (shapes, tessellator, atlas, text) and
   `cockpit::gl::*` (backends). The 0.4 API keeps working; apps opt in.
3. **Names.** Keep the egui names in the code (it is what makes the port checkable
   against Rust), with cockpit-style entry points on top (`deck_open`, `deck_frame`,
   `deck_close`) for apps that do not want the egui vocabulary.
4. **Tests come along.** The shape-for-shape and pixel tests against Rust dumps move with
   it (samples under `tests/samples`), so cockpit CI keeps the parity.
5. **Release.** Cockpit's next minor version (0.5.0), changelog entry per piece, Hangar
   publish only on TeRiRi's go.

## Gaps cockpit will inherit (also in freak-evolution.md)

- No FFI callbacks: blocks the Windows GL window (WndProc). The runtime `std::ui`
  window is the Windows path until then.
- Baked fonts only: other fonts need the font baker run ahead of time (any size of a baked
  font works since 2026-12-20: glyphs are drawn from the baked outlines).
- V3.5 shapes can't hold lists, so state lives in module-level parallel lists keyed by
  ids. That is fine for one UI per process, which is cockpit's model too.
- One Context per process: egui's Context state (input, memory, layers, focus) is module
  globals, so a second "fresh" Context in the same process (a test harness starting a new
  app) inherits whatever the last one left. `raw_pointer_gone` and `input_forget_keys`
  cover the pointer and held keys today; cockpit should grow one `ctx_reset` that clears
  every Context global, the way Rust's tests get a new `egui::Context` per harness.
