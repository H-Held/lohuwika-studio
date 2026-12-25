# 033 - Engine test pins report 1.1, LoHuWiKa dev writes 1.4

- Status: in-progress
- Difficulty: easy (one assertion of one ignored test, test change with evidence)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1 (Claude Code)
- Base: dev
- Branch: ticket/033-report-version-pin
- Merge into: dev
- Needs: none
- Related: studio#032, studio#031, LoHuWiKa#177
- Decision: none
- Version impact: none

## Goal

studio#032 runs the `#[ignore]` engine tests against LoHuWiKa `dev`.
`needs_engine_report_1_1` (`crates/studio-core/tests/run_report.rs`) fails:
`assertion left == right failed, left: "1.4", right: "1.1"`. LoHuWiKa writes
report 1.4 since LoHuWiKa#177 (TC-177-1). `docs/api/report.md` of LoHuWiKa: the
version changes when fields change; MINOR adds optional fields. Studio reads any
1.x (`parse_report` checks MAJOR only) and 1.4 has `time` per measurement. The
test pins the MINOR: bug in the test. Found by studio#032 (2026-12-25), which
cannot merge with a red engine job.

## Requirements

- R1: `needs_engine_report_1_1` passes with LoHuWiKa `dev` (report 1.4) and
  still checks: MAJOR `1`, MINOR at least 1 (times), `has_times()`,
  measurement names and times equal `tests/data/reports/ramp.json`.
- R2: Test change recorded as `TC-033-1` in all five places.

## Edge cases and errors

- Engine writes 1.0 (no times): test fails.
- Engine writes 2.0: `read_report` fails with `STU121`, test fails.

## Affected areas

- `crates/studio-core/tests/run_report.rs`, `docs/TEST_CHANGES.md`

## Out of scope

- No product code change. No other test changes.

## Decisions and assumptions

- 2026-12-25: fault in the studio test, not in LoHuWiKa: 1.4 is a compatible
  MINOR step (LoHuWiKa `docs/api/report.md`, TC-177-1).
