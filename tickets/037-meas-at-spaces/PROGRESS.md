# 037 - Progress

Updated: 2026-12-26 02:20 UTC

## State

Tests C1 to C3 added in `crates/studio-core/tests/run_report.rs`. C1 fails
before the fix, as expected.

## Next step

Fix `measure_times` in `crates/studio-core/src/run_report.rs`: collapse all
whitespace before joining `=`.

## Decisions and assumptions

- 2026-12-26: C3 also checks `max ... at  =  3m` gives no time, so wider
  spacing does not make other functions count.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test run_report` (before fix) | `test result: FAILED. 24 passed; 1 failed; 2 ignored` (`times_at_with_wide_spaces`) |

## Test changes

None. Only new tests.

## Open problems

None.
