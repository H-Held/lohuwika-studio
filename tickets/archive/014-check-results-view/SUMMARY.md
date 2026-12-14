# 014 - Summary

- Result: done. Run adds `--report json <result>.json` (LoHuWiKa#055).
  "Checks" pane (right): `name | value | unit | min | max | result`, PASS
  green, FAIL red, report errors; status bar `<passed>/<total> checks
  passed`; click on a `find ... at=` row sets cursor 1; exit 3 = `Finished`
  with failed checks. Errors `STU120`, `STU121`. Use: [docs/CHECKS.md](../../docs/CHECKS.md).
- Core: `run_report.rs` (`read_report`, `parse_report`, `RunReport`,
  `Measurement`, `Verdict`, `report_path`, `measure_times`, `spice_number`);
  `run.rs`: `--report` argument, `EXIT_CHECKS_FAILED`, default method
  `Runner::report`, `RunControl::report`. fake-engine: flags parsed by name,
  `report <code> <file>`, `fail` writes `{}` report.
- App: `checks.rs` (`ChecksPanel`, `verdict_color`, `short_value`); `lib.rs`
  only field, accessor, 3 calls in `show`.
- New dependencies: none.
- Merged into: not merged (caller merges)
- Version impact: Y
- Last complete progress: no `PROGRESS.md` (short single session); code commit `d2e6ff4`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | **Deviation C3:** time only for `find ... at=<t>`, read from the case's `.meas` line; `trig/targ`, `max`, ... have no time, click does nothing | report 1.0 has no time field; targ time needs crossing search = LoHuWiKa measurement logic (AGENTS: never duplicate engine logic). Fix: LoHuWiKa ticket for a time field, then Studio reads it |
| 2026-12-14 | Report path from new default method `Runner::report`, `RunEvent::Finished` unchanged | no break of other runners and tests (same pattern as 015 `stderr`); fake runners without report show no pane |
| 2026-12-14 | Report `<stem>.json` next to the CSV; removed on `Stopped`, `Failed`, drop | same life as the result; list stays `*.csv` |
| 2026-12-14 | Only exit 3 joins `Finished`; 1, 2, 4 stay `Failed` | R4 changes 004 R5 only for 3 |
| 2026-12-14 | MAJOR check before other fields; `1.x` read | another MAJOR may have other fields (C7) |
| 2026-12-14 | STU120 reasons: OS text, `invalid JSON: ...`, `field '<f>' missing or wrong type`, `unknown result '<r>'` | rd.md gives `<reason>` only |
| 2026-12-14 | Pane drawn before the waveform panel: right side, full height; status bar bottom | "next to the curves"; shown only with a report, so 008/015 layouts unchanged |
| 2026-12-14 | Result from list / "Open result": its `<stem>.json` if present, else no pane (no STU120) | old results have no report; STU120 only when the run named one |
| 2026-12-14 | Value with 6 significant digits, limits full | same as `lohuwika run` table |
| 2026-12-14 | `0/0 checks passed` hidden when the report has no measurements | no noise on runs without `.meas` |
| 2026-12-14 | `spice_number`: suffix as decimal exponent, `mil` = none | same value as LoHuWiKa reads (`3m` = `3e-3` exactly) |

## Rejected approaches

- Crossing search for `trig/targ` in Studio: copies LoHuWiKa logic.
- Extra field in `RunEvent::Finished`: breaks matches in other tickets' code.

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: `pass_report_lists_rows`; core `pass_report_all_rows` |
| C2 | pass: `fail_report_red_and_status`; core `fail_report_counts_and_error` |
| C3 | partial: `click_find_moves_cursor` (find at=3m, cursor field `0.003`). trig/targ: no time, see Decisions |
| C4 | pass: core `exit_3_is_finished` (fake-engine exit 3, result and report kept); GUI `fail_report_red_and_status` (state `Finished`) |
| C5 | pass: core `exit_1_is_failed`, `other_codes_are_failed`; GUI `failed_run_shows_no_checks` |
| C6 | pass: `missing_report_stu120_curves_shown` (exact text); core `missing_report_is_stu120`, `finished_without_report_is_stu120` |
| C7 | pass: `version_2_stu121`; core `version_2_is_stu121` |
| C8 | pass: `pass_report_status`; core `runner_asks_for_report` |
| C9 | pass: `click_without_time_keeps_cursor` (max and trig/targ) |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (Linux, Rust 1.97.0) | 292 passed, 0 failed, 3 ignored |
| `LOHUWIKA_BIN=<LoHuWiKa dev release> cargo test --release --locked -p studio-core --test run_report --test run -- --ignored` | `needs_engine_report` 1 passed, `needs_engine_equals_cli` 1 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`, 1.100.1) | clean, exit 0 |
| `cargo fmt --all --check` | clean |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |

New: 18 tests `studio-core/tests/run_report.rs` (1 ignored, real engine),
10 GUI tests `studio-app/tests/checks.rs`, all fast (< 0.2 s per file).
`speed_medium::waveform_redraw_20_signals_1e6_points` passed in the full run.
Mutation check: no cursor set -> 2 GUI tests fail; exit 3 as `Failed` ->
`exit_3_is_finished` fails.

Test data: `crates/studio-core/tests/data/reports/` = real `lohuwika run
--report json` output of LoHuWiKa `dev` (2026-12-14 release build) for
`pass.cir`, `fail.cir`, `error.cir`; `rc.csv` = CSV of `pass.cir`. Own
netlists, not LoHuWiKa#055 test data (eval Setup): same format, small.

## Test changes

None. Old tests unchanged.

## Open points

- C3 trig/targ: needs a time field in the LoHuWiKa report (MINOR, e.g. report
  1.1). Suggest LoHuWiKa ticket; then Studio reads it instead of `at=`.
- LoHuWiKa without `--report` (before LoHuWiKa#055): every run fails with a usage
  error. Needs says LoHuWiKa#055; no probe added.
- Screenshot by eye not done: pane colours, status bar.
- Merge with 026/028: `lib.rs` `show()` hooks near the waveform calls; `run.rs` `poll`.
- Archive move, board, lock: by the caller at merge.
