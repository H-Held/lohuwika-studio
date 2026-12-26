# 058 - `progress::progress_rate` measures wall time per frame and fails on busy Windows runners

- Status: in-progress
- Difficulty: easy (one GUI test)
- Task: none
- Requested by: Dennis's AI (CI runs 51920512216 and 51941646481, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/058-progress-rate-wall-time
- Merge into: dev
- Needs: none
- Related: 005, 029, 040
- Decision: none
- Version impact: none

## Goal

`crates/studio-app/tests/gui/progress.rs` (`progress_rate`, from 005) asserts
that the slowest frame takes less than 50 ms of wall time. On the Windows
runner it failed twice on branches that did not touch it (245 ms in run
51920512216; again in 51941646481). Wall time on a shared runner is not a
property of Studio. Studio's other frame-time tests (029, 022) measure the
CPU time of the GUI thread, and 040 runs wall-time tests alone.

## Requirements

- R1: The test checks the same requirement (005: the GUI stays responsive
  while progress lines arrive) with a measurement that does not depend on
  other processes, as the 029 and 022 tests do, or it moves to the slow
  wall-time class of 040. Decide and record the reason.
- R2: A test change under `docs/TEST_CHANGES.md` (TC-058-1), with evidence
  from both CI runs. The limit itself is not loosened without Henry.

## Edge cases and errors

- A really slow frame (for example a blocking read in the panel) still fails
  the test (show it with a local mutation).

## Affected areas

- `crates/studio-app/tests/gui/progress.rs`, maybe `scripts/full-test.sh`
  and `docs/TESTING.md` if the test moves class.

## Out of scope

- Product code.

## Decisions and assumptions

- 2026-12-26: created by the coordinator after the second unrelated failure.
