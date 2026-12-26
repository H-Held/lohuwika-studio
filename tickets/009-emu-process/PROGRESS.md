# 009 - Progress

Updated: 2026-12-26 UTC

## State

Locked. Design done, implementation started.

## Next step

`studio-core`: `cosim.rs` (case firmware setting, `list-targets`, emu
process, cosim TOML), runner hooks in `run.rs`, fake emu and fake engine
co-simulation, tests C1 to C11. Then GUI case settings.

## Decisions and assumptions

- 2026-12-26: case firmware setting lives in `studio-project.toml` as
  `[firmware."<case file name>"]` (`file`, `target`, optional `pins`).
  Written with `toml_edit`, other keys stay. Reason: no extra file in
  `cases/` (would show as a case).
- 2026-12-26: emu gets `--listen tcp:127.0.0.1:0`; Studio reads the bound
  port from `listening on tcp:127.0.0.1:<port>`. Same result as "Studio
  picks a free port", without the race between picking and binding.
- 2026-12-26: pin map: optional cosim TOML of the case (format LoHuWiKa
  `docs/api/cosim.md`, one endpoint). Studio copies it next to the result
  and sets `address` and `target`.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
