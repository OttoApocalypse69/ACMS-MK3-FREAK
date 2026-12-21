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

To update: copy `src/lex.fk` and `src/core.fk` from the upstream repository over these two
files, put the changes above back where upstream does not have them yet, and run the
`fks_smoke` and scripting suites.
