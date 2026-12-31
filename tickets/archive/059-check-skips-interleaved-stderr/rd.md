# 059 - `scripts/check-skips.sh` reports a passed test as missing when stderr shares its result line

- Status: done
- Difficulty: easy (log parsing in a script)
- Task: none
- Requested by: Dennis's AI (found by ticket 056, 2026-12-26)
- Locked by: none
- Base: dev
- Branch: ticket/059-check-skips-interleaved-stderr
- Merge into: dev
- Needs: none
- Related: 032, 040, 056
- Decision: none
- Version impact: none

## Goal

In a full run of 056, `scripts/full-test.sh` failed with `missing test in
full run: compat::incompat_dialog_not_shown_for_missing_programs`. The test
had passed, but another test's stderr (`error STU060: ...`) was printed on
the same line as its `... ok`, so `scripts/check-skips.sh` did not see the
result. The next run without changes passed. A full run must not fail for
this.

## Requirements

- R1: A test whose `test <name> ... ok` text is mixed with other output on
  the same line (before or after it) still counts as run.
- R2: A test that really did not run is still reported as missing.
- R3: Both cases have a test (for example a recorded log in the script's
  test data).

## Edge cases and errors

- `ok`, `FAILED` and `ignored` results; the result word split from the name
  by other output.

## Affected areas

- `scripts/check-skips.sh` and its tests; `docs/TESTING.md` if the rule
  changes.

## Out of scope

- Capturing stderr of the tests differently.

## Decisions and assumptions

- 2026-12-26: created by the coordinator from 056's open point.
- 2026-12-26: listed names matched as plain text anywhere in a line; result
  word after `... `, at the line end or at the start of a later line.
