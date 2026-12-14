# 026 - Summary

- Result: done. When another project becomes the open one (File > Open
  project, File > New project), the app does what "Close project" does:
  stop the run, clear the selected case, close the result, close the case
  editor (a modified case is saved first). "Run" stays disabled until a case
  of the new project is selected.
- How: `App::show` keeps the project folder at frame start; at the end
  `after_project_switch` compares. Old and new project both set and
  different: reset. Close (new = none) keeps its own reset before the switch,
  so no second stop.
- Base commit: `317605a` (`dev` at lock time).
- Version impact: Z
- Last complete progress: none (ticket done in one session, no `PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Detect the switch by project folder per frame, not in each open/create path | covers menu open, menu new, any later path; open of the same folder keeps the case |
| 2026-12-14 | Also close result and case editor | R1 "as for Close project"; editor and waveform held files of the old project |
| 2026-12-14 | Failed open with a project open shows its error in the project view | C4 needs `STU012` shown; before, the error was only stored (start screen only). Same guard as the start screen (not while the name dialog shows it) |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: `open_other_project_stops_run` (1 stop, `Stopped`, no `Running: `) |
| C2 | pass: `open_other_project_clears_case_and_run_disabled` (Run disabled, `rc.cir` of B not selected) |
| C3 | pass: same test: click Run, no start, `B/results` empty, `Idle` |
| C4 | pass: `open_other_project_fails_keeps_case` (`STU012` text, A open, case selected, Run enabled, 0 stops; Run starts A's case) |
| C5 | pass: `new_project_while_running_stops_run` |
| edge | pass: `new_project_cancelled_keeps_run` (name dialog cancelled: no stop, still running) |

Fail before fix (`src/` stashed): C1, C2/C3, C4 fail (C1 aborts in the fake
runner's drop after the failed assert).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, Rust 1.97.0) | 269 passed, 1 failed, 2 ignored; failed = `waveform::speed_medium::waveform_redraw_20_signals_1e6_points` (median 30.1 ms, limit 16 ms) at load average about 30-40 from other builds |
| same test alone, load average 11 | `1 passed`, median 7.2 ms: timing flake under load, no waveform code changed here |
| `cargo test --release --locked -p lohuwika-studio --test gui project` | 13 passed, 0 failed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`) | clean, exit 0 |
| `cargo fmt --all --check` (1.97.0 and 1.100.1) | clean |

## Test changes

None. 5 new tests in `crates/studio-app/tests/gui.rs`; helper
`case_selected` reads `toggled` of every node with the name (project tree
lists case names too).

## Open points

- `waveform_redraw_20_signals_1e6_points` fails only under heavy load (as
  in 013); alone it passes.
- Archive move, board, `LOCK.md`: by the caller at merge.
