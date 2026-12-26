# 045 - Summary

## Result

`crates/studio-app/tests/live.rs` passes on Windows again. The test was wrong, not the product.

- `start_shows_stats_yield_and_worst_runs` compared the arguments (`OsString`, byte for byte) with
  `project.join("cases/a.cir")`. On Windows that path keeps the `/`; Studio passes the case list
  entry `...\cases\a.cir`. The `assert_eq!` panicked while the test held the `Calls` mutex guard.
- During the unwind, `LiveSession::drop` called `FakeEngine::stop`, whose `lock().unwrap()`
  panicked on the poisoned mutex: a panic while panicking. Rust aborts the whole binary; Windows
  shows `0xc0000409` (`STATUS_STACK_BUFFER_OVERRUN`, the `__fastfail` of an abort). Not a stack overflow.
- Fix (TC-045-1): expected path `join("cases").join("a.cir")`; the fake engine takes a poisoned
  mutex (`PoisonError::into_inner`), so a failed check is a normal `FAILED`, not an abort.

## Decisions

- 2026-12-26: test bug, not product bug. Reason: Studio passes the path it lists (`cases`,
  `src/run.rs`); on Windows that is the right path.
- 2026-12-26: no larger stack. Reason: no stack overflow; the abort came from the double panic.

## Rejected approaches

- Larger test thread stack (ticket hint): the cause was not the stack.

## Tests

| Command | Result (summary line) |
|---|---|
| Linux, before the fix, expected path made wrong (`cases/b.cir`, local only) | `thread caused non-unwinding panic. aborting.`, SIGABRT: the Windows abort reproduced |
| Linux, after the fix, same wrong path (local only) | `start_shows_stats_yield_and_worst_runs ... FAILED`; 6 passed; 1 failed |
| `cargo test --release --locked -p lohuwika-studio --test live` | 7 passed; 0 failed |
| `cargo clippy --target x86_64-pc-windows-gnu -p lohuwika-studio --all-targets --locked -- -D warnings` | clean |
| CI run 51919594404 on the ticket branch (fix `38988f8`), `Test (windows-2025)` | green; app `live.rs` 7 passed, core `live.rs` 18 passed, 1 ignored |
| CI run 51916709201 on the ticket branch without the fix (C2) | `Test (windows-2025)` red at `tests\live.rs`, `0xc0000409` |
| `scripts/full-test.sh -j 4` (after merge of `dev`) | step 1: 556 passed, 0 failed, 12 ignored; step 2 (`speed_slow`): 1 passed; `full run: ok` |
| fmt, clippy `-D warnings`, `cargo deny check` | clean |

Windows: verified only through GitHub Actions (no Windows machine here). The merge commit with dev
was not run on Windows before the merge; dev CI will show it.

## Test changes

TC-045-1: see Result. Recorded in the test comment, `docs/TEST_CHANGES.md`, board, CHANGELOG and
commit `38988f8` (`Test-Change: TC-045-1`).

## Open points

- The core `live.rs` binary took 2.01 s on Windows (0.17 s on Linux). Likely
  `attach_to_closed_port_fails`: Windows retries a refused connect for about 2 s. Fast class is up
  to 2 s per test; worth a measurement on Windows in a later ticket.

## Version impact

none (test only).

Last complete PROGRESS.md: commit 38988f8 on `ticket/045-windows-live-test-crash`.
