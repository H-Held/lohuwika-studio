# 043 - Run test race: a short fake run can end before the first poll

- Status: in-progress
- Difficulty: easy (test code only, no product code)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#042)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/043-run-after-finish-race
- Merge into: dev
- Needs: none
- Related: 004, 005, 042
- Decision: none
- Version impact: none (test fix)

## Goal

`run::run_after_finish` in `crates/studio-core/tests/run.rs` fails now and
then on a busy machine. The tests stay stable under load.

Found by studio#005 (failed once in a full run) and checked by cleanup
studio#042. The test starts the fake command `ok` a second time and then
asserts `runner.poll() == RunEvent::Running`. `ok` writes the result and
exits at once. `CliRunner::poll` uses `try_wait`, so it gives `Finished`
when the process has already ended. This is a bug in the test, not in
`CliRunner`.

Same pattern, lower risk: `progress::new_engine_no_error`
(`crates/studio-core/tests/progress.rs`, fake run of 100 ms) and
`run::fake_runs_ok` (`run.rs`, `sleep 200`).

## Requirements

- R1: `run_after_finish` checks what it is meant to check (a second start
  after a finished run works and ends `Finished`) without depending on the
  time between `start` and the first `poll`. For example: a second command
  that waits (`sleep <ms>`) or a check that accepts `Running` or `Finished`
  for the first poll.
- R2: The test still fails for a wrong implementation: a runner that
  rejects the second start (`STU032`) or never ends.
- R3: Check the two lower-risk tests named above and fix them the same way
  if needed.

## Edge cases and errors

- Machine under full load (other builds): run the tests 20 times with
  `--test-threads=16` and record the result.

## Affected areas

- `crates/studio-core/tests/run.rs`, maybe `crates/studio-core/tests/progress.rs`,
  `docs/TEST_CHANGES.md`.

## Out of scope

- `CliRunner` and `RunControl` behaviour.

## Decisions and assumptions

- 2026-12-26: a change of the test is a test change (bug in the test,
  evidence: `try_wait` semantics and the `ok` command of `fake-engine`).
  Record it in all five places of WORKFLOW.md.
