# 019 - Test runner view - Eval

## Setup

Commands from `docs/TESTING.md`; `LOHUWIKA_BIN` set for engine checks.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | project with 3 tests, run all | 3 rows, final statuses shown |
| C2 | R1 | negative | project without tests | text `No [[tests]] in this project` |
| C3 | R2 | positive | compare with `lohuwika test --json` | same verdict per test |
| C4 | R2 | negative | fake engine crashes on test 2 | row 2 `error` with exit code and stderr line; tests 1 and 3 finish |
| C5 | R3 | positive | click failing row | waveform view at failing time ±1 sample |
| C6 | R1 | negative | stop during run | runner stops within 3 s, no orphan process |
| C7 | R4 | positive | project CPU limit 2 (studio#006 present) | runner passes `--threads 2` (fake runner records arguments) |
| C8 | R4 | negative | no project limit | no `--threads` argument passed |
| C9 | R3 | negative | click on a passing row | waveform view not opened, row only selected |

## Required tests

- `all`

## Done when

- All checks pass; docs and CHANGELOG (Y).
