# 036 - Progress

Updated: 2026-12-26 06:05 UTC

## State

Fix and tests done. Checks green. Next: full run and merge.

## Next step

Full run (`hold.sh`), SUMMARY.md, archive, merge into `dev`.

## Decisions and assumptions

- 2026-12-26: Path parsing is plain text (`/` and `\` split, drive letter
  `X:\` or `X:/`), not `std::path`. Reason: `std::path` splits only at `/` on
  Linux, so Windows strings could not be tested on Linux.
- 2026-12-26: The case file name is also split at `\` on Linux. A Linux case
  named `a\b.cir` would then also match messages of `b.cir`. Accepted: such
  names are very rare, and LoHuWiKa writes the full path.

## Rejected approaches

- Search the first `:<n>:` anywhere in the message: would read
  `error E1002: x:3: y` as a location of a file `error E1002: x`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test case_doc` before the fix | `test result: FAILED. 20 passed; 2 failed` (new `windows_*` tests: `left: Some(4) right: None` and `left: None right: Some(3)`) |
| same, after the fix | `test result: ok. 22 passed; 0 failed` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings` | `Finished` (no warnings) |

## Test changes

None. Only new tests.

## Open problems

- Not run on real Windows.
