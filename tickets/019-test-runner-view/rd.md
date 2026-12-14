# 019 - Test runner view: project tests, results, jump to the failing time

- Status: blocked
- Difficulty: medium (runner exists from 004; result table and links to the waveform view)
- Task: S5
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/019-test-runner-view
- Merge into: dev
- Needs: studio#004 (done), studio#008 (done), LoHuWiKa#141 (`lohuwika test`, spec `docs/api/test.md`, on LoHuWiKa `dev`)
- Related: studio#014 (check results view), LoHuWiKa INT-09 (rest of the sidecar)
- Decision: decisions/closed/2026-12-14-019-lohuwika-test-interface.md
- Version impact: Y

## Goal

Run all project tests from Studio, see PASS/FAIL, and click a failure to
see the waveform at the failing time.

## Requirements

- R1: Panel "Tests": lists `[[tests]]` of the project; buttons run all, run
  selected, stop.
- R2: Results table: name, status, duration, failing check and value; same
  verdicts as `lohuwika test` (compared in a test).
- R3: Click on a failing row opens the waveform view at the failing time with
  the probed signals.
- R4: Runs use the CPU limit of the project (studio#006 when present, else all cores).

## Edge cases and errors

- Project without tests: panel text `No [[tests]] in this project`.
- `lohuwika test` crashes: row status `error` with the exit code and the last stderr line; other tests continue.

## Affected areas

- `crates/studio-app`, `crates/studio-core/src/run.rs`, tests, `CHANGELOG.md`.

## Out of scope

- Editing tests (later).

## Decisions and assumptions

- 2026-12-11: Order after 004 and 008 (assumed).
- 2026-12-14: Henry: interface = LoHuWiKa#141 (`docs/api/test.md` in LoHuWiKa), spec owned by LoHuWiKa. At merge: adapt `project_tests.rs` and fake engine to it if it differs from `TEST_RUNNER.md`, and make `TEST_RUNNER.md` link to it.
