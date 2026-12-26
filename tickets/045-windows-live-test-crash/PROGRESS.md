# 045 - Progress

Updated: 2026-12-26 08:20 UTC

## State

Cause found and fixed (TC-045-1). Windows CI on the ticket branch next, then full run.

- 6 of the 7 tests of `tests/live.rs` print `ok`; `start_shows_stats_yield_and_worst_runs` has no line.
- That test compares the arguments (`OsString`, byte for byte) with
  `project.join("cases/a.cir")`. On Windows this path has a `/`; Studio gives `...\cases\a.cir`.
  So `assert_eq!` panics while the test holds the `Calls` mutex guard: the mutex is poisoned.
- During the unwind, `Setup` drops the app; `LiveSession::drop` calls `FakeEngine::stop`, which
  calls `lock().unwrap()` on the poisoned mutex: a panic while panicking. Rust aborts; Windows
  reports `0xc0000409` (`__fastfail`), no test result line.

## Next step

Push; check `Test (windows-2025)` of the ticket branch (CI runs on every push). Then full run
(`scripts/full-test.sh -j 4`) and merge.

## Decisions and assumptions

- 2026-12-26: test bug, not a product bug: Studio passes the path of the case list entry.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo clippy --target x86_64-pc-windows-gnu -p lohuwika-studio --all-targets --locked -- -D warnings` (before the fix) | clean (the crash is at run time) |
| `cargo test --release --locked -p lohuwika-studio --test live`, expected path set to `cases/b.cir` (before the fix, local only) | `thread caused non-unwinding panic. aborting.`, SIGABRT: same abort as on Windows |
| same after the fix, `b.cir` (local only) | `start_shows_stats_yield_and_worst_runs ... FAILED`; 6 passed; 1 failed |
| `cargo test --release --locked -p lohuwika-studio --test live` after the fix | 7 passed; 0 failed |

## Test changes

TC-045-1: expected case path with `join("cases").join("a.cir")`; fake engine takes a poisoned mutex. Recorded in the test comment, `docs/TEST_CHANGES.md`, board, CHANGELOG and the commit.

## Open problems

None.
