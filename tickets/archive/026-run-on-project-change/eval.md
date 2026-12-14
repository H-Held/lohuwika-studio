# 026 - Run panel keeps the old project's case after opening another project - Eval

## Setup

Commands from `docs/TESTING.md`. GUI tests with the in-process fake runner of
`crates/studio-app/tests/gui.rs`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | project A, select case, Run (running), File > Open project B | runner got one stop; state line not `Running: ...` |
| C2 | R2 | positive | project A, select case, File > Open project B | "Run" disabled; no case selected |
| C3 | R2 | negative | after C2 click "Run" | runner got no start; `B/results` empty |
| C4 | R1 | negative | project A, select case, File > Open project on a folder without `studio-project.toml` | `STU012` shown, A stays, case still selected, "Run" enabled, no stop |
| C5 | R1 | positive | project A running, File > New project, create B | runner got one stop; "Run" disabled |

## Required tests

- all

## Done when

- All checks and required tests pass.
