# 054 - Progress

Updated: 2026-12-26 12:20 UTC

## State

All tests written (13 new: 11 in `studio-core`, 2 in the GUI) and passing.
Every new test fails under a local mutation of the product code (not
committed). `dev` merged in. Next: full run, CI, merge.

## Next step

`scripts/full-test.sh` inside the machine lock, CI on the pushed branch,
then merge into `dev`.

## Decisions and assumptions

- 2026-12-26: new tests in a module `missing_054` at the end of both
  `tests/stimuli.rs` files, so merges with 056 and 057 stay simple.
- 2026-12-26: STU201 by a file that is not UTF-8: same on every OS. STU204 by
  a read-only file, skipped as root like the tests of studio#023.

## Rejected approaches

- STU204 by a file removed after reading: a lost file is closer to STU205; the
  read-only file is the case `save` handles first.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test stimuli` | `test result: ok. 52 passed; 0 failed; 2 ignored` |
| `cargo test --release --locked -p lohuwika-studio --test stimuli` | `test result: ok. 15 passed; 0 failed; 0 ignored` |

## Test changes

None.

## Open problems

None.
