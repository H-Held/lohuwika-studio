# 051 - Progress

Updated: 2026-12-26 10:55 UTC

## State

Fix in `crates/studio-core/src/stimuli/check.rs`: the running check keeps the
text it checks, so a thread that ends without a result gives `STU202` for
that text; the check copy is removed by a drop guard, also after a panic.
New tests in `crates/studio-core/tests/stimuli.rs`.

## Next step

Full run (`scripts/full-test.sh`) under the shared lock, CI, merge.

## Decisions and assumptions

- 2026-12-26: drop guard `RemoveOnDrop` in `check_copy` instead of
  `catch_unwind`. Reason: the panic still ends the thread (as before), only
  the file goes; no change to the checker trait.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test stimuli`, fix reverted (local only) | `panicking_checker_is_stu202_and_leaves_no_copy ... FAILED`, `check_after_a_panic_works_again ... FAILED`; 35 passed, 2 failed |
| same with the fix | `test result: ok. 37 passed; 0 failed; 2 ignored` |

## Test changes

None.

## Open problems
