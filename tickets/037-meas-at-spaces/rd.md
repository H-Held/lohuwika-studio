# 037 - Check times: at with more than one space or a tab is not found

- Status: in-progress
- Difficulty: easy (one function)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#034)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/037-meas-at-spaces
- Merge into: dev
- Needs: none
- Related: 014, 031, 034
- Decision: none
- Version impact: Z (bug fix)

## Goal

For report 1.0 the check results view takes the time of a `find ... at=<t>`
measurement from the netlist (studio#014), and `at = 3m` counts as `at=3m`.
With two spaces or a tab around `=` the time is lost without a message.

Found by cleanup studio#034 (finding F21).
`crates/studio-core/src/run_report.rs` `measure_times` collapses only one
space on each side (`replace(" =", "=").replace("= ", "=")`).

## Requirements

- R1: `measure_times("t\n.meas tran x find v(a) at  =  3m\n")` gives
  `[("x", 3e-3)]`; also with tabs around `=`.
- R2: `at=3m`, `at = 3m` unchanged.

## Edge cases and errors

- `at =` without a value: no time, as today.
- Other functions (`trig`/`targ`, `max`): still no time.

## Affected areas

- `crates/studio-core/src/run_report.rs`, `crates/studio-core/tests/run_report.rs`, `CHANGELOG.md`.

## Out of scope

- Report 1.1 `time` (studio#031).

## Decisions and assumptions

- 2026-12-26: found in cleanup studio#034 by reading the code.
