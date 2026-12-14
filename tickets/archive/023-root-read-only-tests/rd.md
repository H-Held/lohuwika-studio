# 023 - Read-only save tests fail when run as root

- Status: done
- Difficulty: easy (two tests)
- Task: none
- Requested by: Lucas (ultrasonic board simulation of 2026-12-11)
- Locked by: none
- Base: dev
- Branch: ticket/023-root-read-only-tests
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#121 (same problem in LoHuWiKa)
- Decision: none
- Version impact: none

## Goal

`crates/studio-app/tests/library.rs` test
`part_editor_save_errors_on_read_only_file` sets a file read-only and
expects a save error. As root (Docker, many CI runners) the write succeeds
and the test fails. `crates/studio-core/tests/library.rs`
`save_errors_on_read_only_file_and_keeps_changes` uses the same pattern.
As a normal user all 91 tests pass.

## Requirements

- R1: Each such test first probes whether the read-only file is really
  unwritable. If it is writable, it prints one line
  `skipped: file writable (root?)` and passes.
- R2: As a normal user the tests still check the save error unchanged.

## Edge cases and errors

- Search all tests for `set_readonly(true)` and `from_mode(0o4..)`/`0o5..`
  and treat them the same way.

## Affected areas

- `crates/studio-app/tests/library.rs`, `crates/studio-core/tests/library.rs`,
  other tests found by the search.

## Out of scope

- Product code.

## Decisions and assumptions

- 2026-12-11: seen in `cargo test` as root in the Linux container
  (Studio `dev` `dc5868f`).
