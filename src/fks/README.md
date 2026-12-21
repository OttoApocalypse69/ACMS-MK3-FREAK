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

To update: copy `src/lex.fk` and `src/core.fk` from the upstream repository over these two
files, put the changes above back where upstream does not have them yet, and run the
`fks_smoke` and scripting suites.
