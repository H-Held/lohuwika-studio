# 051 - Summary

- Result: done. A project check whose thread ends without a result (the
  checker panics) now gives `STU202` `check stopped unexpectedly` for the
  text it checked, shown at once; Save no longer says "checking" until the
  next edit. The `.studio-check-*` copy is removed also after a panic.
- Code: `crates/studio-core/src/stimuli/check.rs`: `ProjectCheck` keeps the
  checked text next to the receiver; `check_copy` removes the copy with a
  drop guard (`RemoveOnDrop`). Docs: `docs/STIMULI.md`.
- Merged into: dev.
- Version impact: patch (Z), CHANGELOG under "Fixed".
- Last complete progress: commit `f87c25c`, `tickets/051-project-check-thread-death/PROGRESS.md`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | Drop guard instead of `catch_unwind` | the panic still ends the thread as before; only the file goes; no change to the `ProjectChecker` trait |
| 2026-12-26 | Message text unchanged (`check stopped unexpectedly`) | it existed already; only who sees it changed |

## Rejected approaches

- `catch_unwind` around the checker: needs `UnwindSafe` bounds or
  `AssertUnwindSafe`; more change for the same result.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test stimuli`, fix reverted (local only) | `panicking_checker_is_stu202_and_leaves_no_copy ... FAILED`, `check_after_a_panic_works_again ... FAILED`; 35 passed, 2 failed |
| same with the fix | `test result: ok. 37 passed; 0 failed; 2 ignored` |
| `scripts/full-test.sh -j 4` (`77f3eac`, with 049, Linux) | `full run: ok`; step 1: 575 passed, 0 failed, 13 ignored; step 2: `speed_slow::waveform_redraw_wall_time ... ok`; step 3: 589 listed tests, none missing |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| GitHub Actions `rust` on the branch (`fbac634`, run 51939053909) | all 5 jobs green: Linux, macOS, Windows, real engine, dependencies |

New tests (`crates/studio-core/tests/stimuli.rs`):
`panicking_checker_is_stu202_and_leaves_no_copy` (C1, C2, negative: exact
code and text, Save blocked, no copy left) and
`check_after_a_panic_works_again` (C3, positive: next edit checked, Save
allowed, no copy left). Both fail without the fix.

## Test changes

None. Only new tests.

## Open points

- None.
