# 041 - Summary

## Result

The "Live" panel attached to `lohuwika live` shows one table per layout check: totals and changed values with before, after and trend, highlighted
for 2 s. `error` lines (E1420 and others) are red lines below the status. Tables and statistics of the state before stay until the next state.
Docs: `docs/LIVE.md`, `docs/TESTING.md`. Version impact: Y.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | an `error` line with a newer `board_rev` keeps the runs; before, every newer line cleared them | the real program gives E1420 the next `board_rev` (recorded stream): R3 asks to keep the last state |
| 2026-12-31 | a table stays until the next line of its check and says `of board state <n>` when it is older | a check that fails must not look like a check without result |
| 2026-12-31 | word `new` in the first column besides the colour | colour alone is not seen by everybody, and tests can read it |
| 2026-12-31 | a `layout` line without `summary` or `changed` is skipped | LoHuWiKa always sends both; half a line must not replace a table |
| 2026-12-31 | at most 100 rows per table, then `and <n> more` | a moved group of parts changes hundreds of values |

## Tests

| Command | Result |
|---|---|
| `scripts/full-test.sh -j 3` at `1ed41a03` (Linux, local) | full run: ok; 619 passed, 0 failed, 14 ignored |
| ignored test `needs_engine_live_board` with the real `lohuwika live` (LoHuWiKa dev `5b342096` with cleanup 383) | ok; also in the CI job with the real engine |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check`, `cargo deny check` | ok |
| CI at `1ed41a03` | 52909912218: Linux, Windows, macOS, real engine, cargo deny: success |

`tests/data/live/layout.jsonl` is a recorded stream of the real program with an own small board. Only a temporary folder was cut from one path.

## Test changes

None.

## Open points

- Findings of the checks: only their number is shown. `params` lines are not shown.
- Studio does not start `lohuwika live` (out of scope). Not tried with KiCad open on the same board.
- Last complete progress: commit `1ed41a03`.
