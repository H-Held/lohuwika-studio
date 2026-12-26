# 051 - Progress

Updated: 2026-12-26 10:50 UTC

## State

Fix in `crates/studio-core/src/stimuli/check.rs`: the running check keeps the
text it checks, so a thread that ends without a result gives `STU202` for
that text; the check copy is removed by a drop guard, also after a panic.
New tests in `crates/studio-core/tests/stimuli.rs`.

## Next step

Fails-before run, docs, CHANGELOG, full run, CI, merge.

## Decisions and assumptions

- 2026-12-26: drop guard `RemoveOnDrop` in `check_copy` instead of
  `catch_unwind`. Reason: the panic still ends the thread (as before), only
  the file goes; no change to the checker trait.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
