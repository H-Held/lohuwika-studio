# 014 - Show measurement and check results - Eval

## Setup

`cargo build --release --locked`. Report files from LoHuWiKa#055 test data copied to `crates/studio-core/tests/data/reports/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | kittest with passing report | pane lists all rows, `PASS` green |
| C2 | R1, R2 | negative | failing report | `FAIL` red, status `0/1 checks passed` |
| C3 | R3 | positive | click `trig/targ` row | cursor at targ time |
| C4 | R4 | positive | fake lohuwika exit 3 with report | state `Finished`, not `Failed`, result kept |
| C5 | R4 | negative | fake lohuwika exit 1 | state `Failed` as studio#004 |
| C6 | - | negative | report deleted | `STU120` text, curves shown |
| C7 | - | negative | `report_version` `2.0` | `STU121: check report version 2.0 not supported` |
| C8 | R2 | positive | passing report | status `1/1 checks passed` |
| C9 | R3 | negative | click row of `max` measure (no time) | cursor unchanged |

## Required tests

- `all`

## Done when

- All checks pass.
