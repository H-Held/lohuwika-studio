# 037 - Progress

Updated: 2026-12-26 02:40 UTC

## State

Fix done: `measure_times` collapses all whitespace to single spaces, then
joins `=`. Tests C1 to C3 pass. CHANGELOG entry added.

## Next step

Full run and merge.

## Decisions and assumptions

- 2026-12-26: C3 also checks `max ... at  =  3m` gives no time, so wider
  spacing does not make other functions count.

## Ideas

## Rejected approaches

- Regex for `\\s*=\\s*`: new dependency for one line; split and join is enough.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test run_report` (before fix) | `test result: FAILED. 24 passed; 1 failed; 2 ignored` (`times_at_with_wide_spaces`) |
| same, after fix | `test result: ok. 25 passed; 0 failed; 2 ignored` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |

## Test changes

None. Only new tests.

## Open problems

None.
