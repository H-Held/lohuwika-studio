# 037 - Summary

## Result

`measure_times` (`crates/studio-core/src/run_report.rs`) finds the time of
`find ... at  =  3m` with more than one space or a tab around `=` (cleanup
studio#034, finding F21). The line is first split on whitespace and joined
with single spaces; then one space on each side of `=` is removed as before.
`at=3m` and `at = 3m` are unchanged.

## Decisions

- 2026-12-26: split and join instead of a regex. One line, no new code path.
- 2026-12-26: the negative test also checks `max ... at  =  3m` gives no time,
  so wider spacing does not make other functions count.

## Rejected approaches

- Regex for whitespace around `=`: more code than needed for one line.

## Tests

New in `crates/studio-core/tests/run_report.rs`:

- C1 positive `times_at_with_wide_spaces`: two spaces, tabs, mixed. Fails
  before the fix (commit 6f774a5):
  `test result: FAILED. 24 passed; 1 failed; 2 ignored` (only this test).
- C2 positive `times_at_narrow_forms_unchanged`: `at=3m`, `at = 3m`,
  `at =3m`, `at= 3m`.
- C3 negative `times_at_without_value`: `at =`, `at  =  `, tabs without a
  value, and `max` with wide `at`: no time.

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test run_report` (after fix) | `test result: ok. 25 passed; 0 failed; 2 ignored` |
| `cargo test --workspace --release --locked --no-fail-fast -- --show-output` (after merge of dev, c8ae12d) | 38 suites, 456 passed, 0 failed, 8 ignored; exit 0 |
| `scripts/check-skips.sh <log of the run above>` | exit 0 |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |

A first full run on 65baa28 was green too (456 passed); dev then got 032
(CI, script, docs), so the run was repeated after the merge.

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

Z (bug fix).

## Last complete PROGRESS.md

Commit 65baa28.
