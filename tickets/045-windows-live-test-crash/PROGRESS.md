# 045 - Progress

Updated: 2026-12-26 07:50 UTC

## State

Cause found from the CI log of run 51911319969 and the code. Fix next.

- 6 of the 7 tests of `tests/live.rs` print `ok`; `start_shows_stats_yield_and_worst_runs` has no line.
- That test compares the arguments (`OsString`, byte for byte) with
  `project.join("cases/a.cir")`. On Windows this path has a `/`; Studio gives `...\cases\a.cir`.
  So `assert_eq!` panics while the test holds the `Calls` mutex guard: the mutex is poisoned.
- During the unwind, `Setup` drops the app; `LiveSession::drop` calls `FakeEngine::stop`, which
  calls `lock().unwrap()` on the poisoned mutex: a panic while panicking. Rust aborts; Windows
  reports `0xc0000409` (`__fastfail`), no test result line.

## Next step

Test change TC-045-1: expected path with `join("cases").join("a.cir")`; fake engine takes a
poisoned lock, so a failing check is a normal test failure. Check the abort mechanism on Linux.

## Decisions and assumptions

- 2026-12-26: test bug, not a product bug: Studio passes the path of the case list entry.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

TC-045-1 (planned): see Next step.

## Open problems

None.
