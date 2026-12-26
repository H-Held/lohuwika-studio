# 041 - Live layout view - Eval

## Setup

Commands from `docs/TESTING.md`; a fake stream server in the tests replays
recorded JSON lines of `lohuwika live` (LoHuWiKa `docs/api/live.md`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `#[ignore]` test with the real `lohuwika live` (`LOHUWIKA_BIN`): attach, move a part | `mc_stats` of the new `board_rev` shown |
| C2 | R1 | negative | attach to a port where nothing listens | `STU222` with the port, nothing shown |
| C3 | R2 | positive | replay `layout` lines | table updated, changed items highlighted, highlight off after 2 s |
| C4 | R2 | negative | `layout` line for an unknown check | row added with the check name, no crash |
| C5 | R3 | positive | replay an `error` line with `E1420` | status line with the code, last state visible |
| C6 | R3 | negative | `error` line of an older `board_rev` | ignored |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).
