# 040 - Wall-time redraw test fails in local full runs under load

- Status: done
- Difficulty: easy (docs and a script, no product code)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#034)
- Locked by: none
- Base: dev
- Branch: ticket/040-wall-time-full-run
- Merge into: dev
- Needs: none (studio#032 done 2026-12-26)
- Related: 029, 006, 021, 034
- Decision: `decisions/closed/2026-12-15-029-wall-time-ci-step.md`; open: `decisions/closed/2026-12-26-040-agents-full-run-command.md`
- Version impact: none

## Goal

`speed_slow::waveform_redraw_wall_time` measures wall time (studio#029). CI
runs it alone (decision 2026-12-15, option A). The local full run
`cargo test --workspace --release --locked` still runs it in parallel with
all other tests. It failed there in the full runs of 021 (load 8, median
19.7 ms) and 006 (load 15, median 21.2 ms) and passed alone each time. Every
agent then reruns it by hand, and the full-run result is red although the
code is fine. Found by cleanup studio#034 (finding F26). In the 034 full run
(load about 3) it passed.

## Requirements

- R1: the documented local full run gives the same verdict as CI: all tests
  except the wall-time test in parallel, then the wall-time test alone with
  `--test-threads=1`, both part of the full run and both must pass.
- R2: no test is dropped: a run that leaves out the wall-time test is not a
  full run (the 032 skip check must find it).

## Edge cases and errors

- Wall-time test fails alone: the full run is red (no retry, no loosened
  limit; the 16 ms limit stays).

## Affected areas

- `docs/TESTING.md`; optional script `scripts/full-test.sh`.

## Out of scope

- Limits, time class and code of the test. `docs/WORKFLOW.md` (protected);
  if its command must change, ask Henry.

## Decisions and assumptions

- 2026-12-26: found in cleanup studio#034, from the 006 and 021 summaries.
