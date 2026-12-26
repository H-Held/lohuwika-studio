# 040 - Progress

Updated: 2026-12-26 UTC

## State

`scripts/full-test.sh` and `scripts/check-skips.sh --list` written,
`docs/TESTING.md` section "Full run". Checks C1 to C3 next.

## Next step

C1 full run with a parallel `cargo build --release`, C2 with a temporary
20 ms sleep, C3 from the C1 logs without step 2.

## Decisions and assumptions

- 2026-12-26: step 2 runs every `speed_slow` test (filter `speed_slow`,
  `--test-threads=1`), not only the wall-time test by name. Same filter as
  step 1 skips, so a new `speed_slow` test cannot fall between the steps.
- 2026-12-26: R2 check in `scripts/check-skips.sh` (the 032 skip check), new
  option `--list <file>`: every `<name>: test` line of `cargo test -- --list`
  needs a result line. Without `--list` the script works as before, so CI
  (protected `.github/`) is unchanged.
- 2026-12-26: the script fails on root skip lines as CI does (R1: same
  verdict as CI).

## Tests

| Command | Result (summary line) |
|---|---|
| `check-skips.sh --list` on hand-made logs | missing name reported, exit 1; complete, exit 0; without `--list` as before |

## Test changes

None.

## Open problems

- `AGENTS.md` (protected) still names `cargo test --workspace --release
  --locked` as "All tests".
