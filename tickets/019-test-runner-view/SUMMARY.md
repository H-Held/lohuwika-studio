# 019 - Summary

- Result: done, against an **assumed** `mspice test` interface: MSpice has
  no `mspice test` yet (INT-09 open, no ticket). "Tests" panel (menu bar
  button, left): `[[tests]]` of `<name>.mspice.toml`, Run all, Run
  selected, Stop tests; table `name | status | duration | failing check |
  value`; crash = row `error` with `exit code <n>: <last stderr line>`,
  the others run; click on a failing row opens the waveform at the failing
  time with the probed signals. Errors `STU190` to `STU192`. Use and
  interface: [docs/TEST_RUNNER.md](../../docs/TEST_RUNNER.md).
- Core: `project_tests.rs` (`project_tests`, `tests_file`,
  `project_threads`, `test_args`, `parse_test_report`, `TestEngine`,
  `CliTestEngine`, `TestSession`, `TestRow`, `TestStatus`); `run_report.rs`
  JSON helpers `pub(crate)`. fake-engine: `test` command, behaviour per test
  from `fake = "..."`, argument log `fake_args_log`.
- App: `tests_panel.rs` (`TestsPanel`); `WaveformPanel::focus`; `lib.rs`
  field, `with_test_engine`, accessor, menu button, 2 calls in `show`,
  settings path.
- New dependencies: none.
- Merged into: not merged (caller merges)
- Version impact: Y
- Last complete progress: no `PROGRESS.md` (single session); code commit `b1badd2`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | **Assumed CLI** `mspice test <file> --test <name> --json -o <csv> [--threads <n>]`, JSON `test_report_version` 1.0 on stdout, exit 0/3/other as `mspice run` | no `mspice test` on MSpice `dev`; ticket Needs did not name INT-09. Assume, record, continue (AGENTS). All of it in `project_tests.rs` + fake-engine, so INT-09 can differ at low cost |
| 2026-12-14 | One process per test, not one `mspice test` for all | C4: crash on test 2 must leave tests 1 and 3 running; Stop ends exactly one process; per-test result CSV for the waveform |
| 2026-12-14 | Tests in the only `*.mspice.toml` of the project folder; several = STU190 | same file and rule as `mspice report` (MSpice#096); KICAD_FORK.md section 8 names `mspice test project.mspice.toml` |
| 2026-12-14 | Studio reads only `name` and `expect[].probe` | listing and signal choice; verdicts only from MSpice (AGENTS: no engine logic) |
| 2026-12-14 | R4 without studio#006: `threads = <n>` (n from 1) in `studio-project.toml` gives `--threads <n>`; missing, `"auto"`, invalid: no argument | C7 needs a project limit; C8 forbids `--threads` without one. studio#006 owns the key and STU051; note: 006 R2 "always pass `--threads`" contradicts C8, 006 decides on merge |
| 2026-12-14 | Buttons "Run all", "Run selected", "Stop tests"; heading "Project tests"; menu button "Tests" | "Stop" and "Run" already exist in the run view; kittest finds buttons by label |
| 2026-12-14 | Panel closed by default, opened by the menu button | layouts of the other GUI tests and screenshots unchanged |
| 2026-12-14 | Failing time view: cursor 1 exactly at the reported time, view 20 % of the run around it (`FOCUS_SPAN`), only probed signals on | "at the failing time" visible; C5 ±1 sample holds exactly |
| 2026-12-14 | Result CSV `results/test-<name>-<UTC>.csv`, kept for pass/fail, removed for error/stopped | same life as run results (studio#004); appears in the result list |
| 2026-12-14 | Error row text: last non-empty stderr line (run view uses the first) | rd.md edge case says "last stderr line" (Rust panics end there) |
| 2026-12-14 | Exit 0/3 but unreadable JSON: row `error STU191: ...` | a verdict never guessed |
| 2026-12-14 | Run all reads the project file again; Run selected does not | selection indices stay valid |
| 2026-12-14 | Table in a vertical scroll area only | `ScrollArea::both` put its floating horizontal bar over the last row: clicks there missed (found by `run_selected_only`) |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: GUI `run_all_three_rows`; core `lists_three_tests`, `run_all_three_final` (fake-engine processes) |
| C2 | pass: GUI `no_tests_text` (exact text, no file and file without `[[tests]]`); core `no_tests_empty` |
| C3 | partial: core `verdicts_equal_cli_json` (fake-engine `test --json` of all tests vs. Studio per test: same verdict per test). Real engine: `needs_engine_test_verdicts` (`#[ignore]`) fails today: `mspice test` missing (checked with MSpice `dev` release build) |
| C4 | pass: core `crash_on_test_2_others_finish` (exit 101, text exact, tests 1 and 3 pass/fail); GUI `crash_on_test_2` |
| C5 | pass: GUI `click_failing_row_opens_waveform` (result CSV open, cursor within 1 sample of 0.5 ms, field `0.0005`, only `v(in)`, `v(out)` on, view contains the time) |
| C6 | pass: core `stop_within_3_s_no_orphan` (real process, tick file stops growing, next test not started, CSV removed), `drop_ends_process`; GUI `stop_during_run`, `close_project_stops_tests` |
| C7 | pass: core `project_limit_passes_threads` (fake-engine argument log `--threads 2`); GUI `project_limit_two` |
| C8 | pass: core `no_limit_no_threads_argument` (missing, `"auto"`, 0, -1, 1.5); GUI `no_project_limit` |
| C9 | pass: GUI `click_passing_row_only_selects` (no waveform, row 0 selected; not-run row the same) |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (Linux, Rust 1.97.0) | 341 passed, 0 failed, 4 ignored |
| `MSPICE_BIN=<MSpice dev release> cargo test --release --locked -p studio-core --test project_tests -- --ignored` | `needs_engine_test_verdicts` 1 failed (expected: no `mspice test`) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`) | clean |
| `cargo fmt --all --check` | clean |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |

New: 16 tests `studio-core/tests/project_tests.rs` (1 ignored, real
engine), 12 GUI tests `studio-app/tests/tests_panel.rs`; both files under
0.5 s (fast class). Test data `crates/studio-core/tests/data/tests/`:
`rc.cir` (copy of `reports/pass.cir`), `rc.mspice.toml` in the
KICAD_FORK.md section 8 format.

## Test changes

None. Old tests unchanged.

## Open points

- Question for Henry (MSpice side): adopt the assumed `mspice test`
  interface in INT-09, or tell Studio the real one? Options: (a) INT-09
  takes docs/TEST_RUNNER.md as its CLI/JSON spec: Studio works as is;
  (b) INT-09 defines its own: one follow-up Studio ticket for
  `project_tests.rs` and fake-engine. Recommendation: (a), plus an MSpice
  ticket for INT-09 so `needs_engine_test_verdicts` can pass.
- studio#019 Needs should also name MSpice INT-09 (board on `dev`, not
  changed here).
- studio#006 merge: replace `project_threads` with its setting; settle
  "always `--threads`" (006 R2) vs. C8 of this ticket.
- Screenshot by eye not done: panel, colours, waveform at the failure.
- Archive move, board, lock: by the caller at merge.
