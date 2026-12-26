# 005 - Progress

Updated: 2026-12-26 02:50 UTC

## State

Code, tests, docs and pictures done. All checks C1 to C16 pass locally (C13 by a scratch render of a real run).

## Next step

Full run, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-26: field names of rd.md R1 match the real format of LoHuWiKa#019 schema 1. No format change needed.
- 2026-12-26: `Runner::stderr()` and the `STU031` line leave out progress lines. Reason: the real engine writes
  `start` first, so the first stderr line would be JSON; engine messages (studio#015) need text only.
- 2026-12-26: a JSON object with `event` and a used field of the wrong type is a problem line (whole line dropped);
  an unknown `event` value is skipped silently (stability rule of PROGRESS_JSON.md).
- 2026-12-26: percent rounded down, so 100 % shows only at the end; period shown with at most 6 significant digits
  (the engine gives `0.00001000218168158715`).
- 2026-12-26: STU040 rule: exit 2 and a line with `unknown option` and `'--progress` (text of `usage_error` in
  LoHuWiKa `crates/lohuwika-cli/src/lib.rs`, before 019 `unknown option '--progress=json'`). Checked before STU050.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --lib --test progress --test run --test threads` | 17, 11 (1 ignored), 19, 11 passed |
| `cargo test --release --locked -p lohuwika-studio --test gui progress` | 4 passed |
| `LOHUWIKA_BIN=<LoHuWiKa dev 72edbaf2> cargo test --release -p studio-core --test progress -- --ignored` (C10) | 1 passed |
| same with `--test run --test threads --test run_report -- --ignored` | 1, 2, 1 passed |
| C13: scratch kittest render of a real 40 ms buck run (not committed) | at 47 %: `47 %`, `Pattern: off, period - s`, `Cache: 0 hits, 0 misses` |

## Test changes

None.

## Open problems

- `run::run_after_finish` (old test) failed once under load: the `ok` fake ended before the first `poll`. Not changed.
- Studio does not pass `--steady`, so the pattern line shows `off` unless a later ticket adds it.
