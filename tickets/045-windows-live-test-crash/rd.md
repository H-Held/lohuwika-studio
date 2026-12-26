# 045 - Windows CI red: `tests/live.rs` crashes with STATUS_STACK_BUFFER_OVERRUN

- Status: in-progress
- Difficulty: easy (one test binary, crash on Windows only; cause to find)
- Task: none
- Requested by: Henry (standing order; found while merging studio#035 and 040)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/045-windows-live-test-crash
- Merge into: dev
- Needs: none
- Related: studio#022, studio#035
- Decision: none
- Version impact: none

## Goal

`dev` is red on `Test (windows-2025)` since studio#022 (live Monte Carlo
panel, `fb16ec0`). Linux and macOS are green. First red run: 51904125046
(`tickets: add 043 and 044`), again 51905435826 and 51911319969 (2ef3317).
The test binary of `crates/studio-app/tests/live.rs` (7 tests) ends with
`process didn't exit successfully: ... live-....exe --skip speed_slow (exit
code: 0xc0000409, STATUS_STACK_BUFFER_OVERRUN)`; no test result line.
`0xc0000409` is also the Windows code of a Rust abort (`__fastfail`), for
example a stack overflow or a panic while panicking.
Cargo stops at this binary, so all later Windows tests (`studio-core`,
studio#035 report tests) do not run on `dev`.

## Requirements

- R1: `tests/live.rs` passes on Windows, Linux and macOS; job `Test
  (windows-2025)` green. First find out whether the test or the product is
  wrong (run the binary with `--nocapture --test-threads=1` in CI on the
  ticket branch to find the test).
- R2: if the test is wrong: test change with `TC-045-n`, all five places.

## Edge cases and errors

- Stack overflow in a GUI harness test (Windows thread stacks are smaller):
  fix the cause; a larger stack only with a reason in `SUMMARY.md`.

## Affected areas

- `crates/studio-app/tests/live.rs`, maybe `crates/studio-app/src/live_panel.rs`,
  `crates/studio-core/src/live.rs`

## Out of scope

- Other Windows behaviour.

## Decisions and assumptions

- 2026-12-26: found from the dev CI logs; not reproduced here (no Windows
  machine).
