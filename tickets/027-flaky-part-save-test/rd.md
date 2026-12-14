# 027 - GUI test part_editor_saves_with_backup failed once

- Status: done
- Difficulty: medium (rare timing failure, cause not known yet)
- Task: none
- Requested by: Henry (found by cleanup studio#024)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/027-flaky-part-save-test
- Merge into: dev
- Needs: none
- Related: 018, 024
- Decision: none
- Version impact: Z (product fix, see SUMMARY.md)

## Goal

Tests that fail by chance hide real errors. In cleanup studio#024,
`crates/studio-app/tests/library.rs` `part_editor_saves_with_backup` failed
once in a full `cargo test --workspace --release --locked` run (Linux, Rust
1.97.0): `No nodes found matching the query: By { label: "Saved" }` at line
370, right after one `harness.run()` following the Save click. The tree still
showed "Close without saving" and "Checking...". It passed in 51 other runs,
also under full CPU load. The code the test uses was not changed by 024
(only how error lines are drawn). Context: that run came right after a
build of the base commit in a second worktree sharing the same `target/`;
the `library` test binary was rebuilt for the branch sources. If the cause
cannot be found in R1, record "not reproduced" with the run count and close.

## Requirements

- R1: Cause found and written into `SUMMARY.md`: test timing (live check
  thread, frames per `harness.run()`) or a product bug (Save click lost while
  a check runs).
- R2: Product bug: fixed, with a test that fails before the fix. Test timing:
  test waits for "Saved" with a time limit (as `wait_for`), recorded as test
  change if an expectation or limit changes.
- R3: 200 runs of `cargo test --release --locked -p mspice-studio --test library` pass.

## Edge cases and errors

- Save on a read-only file: `STU182` text unchanged
  (`part_editor_save_errors_on_read_only_file`).

## Affected areas

- `crates/studio-app/tests/library.rs`; if product bug:
  `crates/studio-app/src/library.rs`.

## Out of scope

- Expected file content and backup checks of the test.

## Decisions and assumptions

- 2026-12-14: found in cleanup studio#024 (finding F24).
- 2026-12-14: `part_editor_save_errors_on_read_only_file` (crates/studio-app/tests/library.rs:409) failed once on macOS-15 (run 49272772171, branch 008, code not touched), passed on rerun. Same family?
