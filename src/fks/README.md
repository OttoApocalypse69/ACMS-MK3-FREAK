# FreakScript, vendored

`lex.fk` and `core.fk` are the FreakScript package (compiler, VM, GC and embedding API) from
[FREAK-lang-dev/freakscript](https://github.com/FREAK-lang-dev/freakscript), copied at commit
`1bf2add` (v0.1, 2026-12-19). ACMS runs `.fks` scripts with it, next to Lua scripts.

It is a copy rather than a Hangar dependency because the package is not published yet. Changes
made here are listed below; each is meant to go upstream, after which the copy is replaced by
the dependency.

| Change | Why |
|---|---|
| A curse raised in a library unit (a file named `<...>`) is named after the line that called into it (`library_code`, `curse`). | The ACMS API is half FreakScript (`<acms>`): a refused request is cursed there, and the user needs the line of their own script, as Lua's error levels give. |
| A time limit per run: `fks_set_time_limit`, `fks_restart_clock`, `fks_add_time`, `fks_out_of_time` (checked every 4096 steps in `vm_loop`). | ACMS stops a script after 10 seconds, not counting time spent in dialogs; a step budget can't say seconds. |
| `fks_load_into(space, name, source)`: the unit's top-level names (tasks, bindings, imports, shapes, variants, doctrines) are bound only in that space; it still sees everything from `fks_load`. | Every script file has globals of its own, as every Lua script has its own environment, and the console keeps its variables from line to line. |
| `fixed` is kept per global slot (`gl_fixed`) and a type annotation keeps the type it meant where it was written (`td_type`, `td_doc`), instead of both going by name. | Needed for spaces. It also fixes a module's `fixed pilot x` blocking an unrelated `x` in the script that uses it. |
| Memory: live words count toward the cell budget (`word_cells`), and a long native (`repeat`, `join`, `replace`, sorting…) checks the clock and the longest word allowed (`still_time`, `room_for_text`, `MAX_WORD_BYTES`). | A script that builds a huge word or list must be cursed, not take the application down. |
| Output: `fks_set_output_limit`, `fks_output_was_cut`, `fks_output_lines`, `fks_output_line`. | The Script Console shows the last 1000 lines; a script that prints in a loop must not fill memory. |
| `fks_refuse(msg)`: answers a waiting host call with a curse named at the user's line; `fks_abandon()` drops a waiting run. | A host that says no to a request, or whose window is closed while a dialog is open. |
| `fks_export_space(space)`: a space's public names are reachable as `space::name`; names starting with `__` are hidden from units that are not library units; a unit can't `impl` a shape that another space owns. | The application's own functions are `app::…`, and scripts can't change shapes they share. |
| Host-side reading and building: `fks_arg_tag`, `fks_arg_shape`, `fks_arg_field_tag`, `fks_arg_field_num`, `fks_arg_list_length`, `fks_arg_list_tag`, `fks_arg_list_word`, `fks_shape_id`, `fks_return_shape`, `fks_return_some_word`, `fks_shape_handles`, `fks_add_weight`, `fks_collections`. | Host objects (images, selections) are FreakScript shapes holding a handle: the host needs to read them, make them, weigh them and learn which ones the collector dropped. |
| A closure's body may be one statement: `\|\| say "hi"`. | The bible allows it; v0.1 refused it. |

To update: copy `src/lex.fk` and `src/core.fk` from the upstream repository over these two
files, put the changes above back where upstream does not have them yet, and run the
`fks_smoke` and scripting suites.
