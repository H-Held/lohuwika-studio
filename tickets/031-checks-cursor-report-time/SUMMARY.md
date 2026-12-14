# 031 - Summary

- Result: done. Report 1.1 (LoHuWiKa#142) read: `Measurement::time`,
  `RunReport::has_times`, `REPORT_TIME_MINOR`. Click on a row with `time`
  moves cursor 1 there (trig/targ, max, min, find). `time` `null`: no move,
  hover `NO_TIME_REPORT`. With 1.1 no netlist lookup of `at=` (R3). Report
  1.0: 014 behaviour unchanged. Use: [docs/CHECKS.md](../../docs/CHECKS.md).
- Core: `run_report.rs` (`time`, `has_times`). App: `checks.rs` (`load`
  takes times from the report for 1.1, hover text per version).
- New dependencies: none.
- Merged into: dev
- Version impact: Z
- Last complete progress: no `PROGRESS.md` (short single session).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-15 | MINOR >= 1 reads `time`; no or non-numeric MINOR = 1.0 rules | `time` came with 1.1; later 1.x keep 1.0/1.1 fields (report.md) |
| 2026-12-15 | 1.1 entry without `time`: no time, no error; `time` of wrong type: STU120 `field 'time' missing or wrong type` | 014 test `minor_version_read` reads a 1.3 report without `time`; must stay unchanged. Wrong type is a broken report |
| 2026-12-15 | 1.0 with a `time` field: ignored | 1.0 defines no `time` |
| 2026-12-15 | New hover text for `null` in 1.1; 1.0 keeps `NO_TIME` | R2 "hover text says why"; 014 text unchanged |
| 2026-12-15 | `measure_times` kept, used only for 1.0 | R1: 1.0 still read as today |
| 2026-12-15 | Test data `ramp.cir`: PWL ramp 0 to 5 V, 1 ms to 2 ms; trig/targ 0.5 V to 2.5 V | targ crossing exactly 1.5 ms (C1) from the real engine |
| 2026-12-15 | CHANGELOG under "Fixed" | impact Z; completes 014 C3 |

## Rejected approaches

- `time` required in 1.1+: breaks 014 test `minor_version_read`.
- Hand-written 1.1 report: eval C6 wants real engine output.

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: GUI `click_trig_targ_moves_cursor_1_1` (cursor 0.0015); core `report_1_1_times` |
| C2 | pass: GUI `click_max_min_find_moves_cursor_1_1` (max 2 ms, min 1.2 ms, find 3 ms) |
| C3 | pass: GUI `click_null_time_keeps_cursor_1_1` (avg and undefined: cursor stays, hover text) |
| C4 | pass: all 10 GUI and 18 core tests of 014 unchanged and green; `report_1_0_hover_text`, `report_1_0_has_no_times` |
| C5 | pass: `report_2_0_with_times_is_stu121`; 014 version-2 tests |
| C6 | pass: `needs_engine_report_1_1` (`--ignored`, LoHuWiKa `dev` 80d68d8) |
| R3 | pass: GUI `report_1_1_ignores_netlist_at` |

Mutation check: 1.1 times ignored -> 4 GUI tests fail; hover text always
`NO_TIME` -> `click_null_time_keeps_cursor_1_1` fails.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` | 328 passed, 1 failed (`speed_slow::waveform_redraw_wall_time`, load 16-19, not touched by 031), 4 ignored |
| real engine `--ignored` (`run_report`, `run`) | 3 passed |
| clippy (Docker rust:1.100), fmt, cargo deny | clean / ok |

## Test changes

None. 014 helper `finish` now calls `finish_with` (CSV choice), same
behaviour.

## Open points

- `waveform_redraw_wall_time` flaky under load (decision
  2026-12-15-029-wall-time-ci-step open).
- Screenshot by eye not done (hover text).
