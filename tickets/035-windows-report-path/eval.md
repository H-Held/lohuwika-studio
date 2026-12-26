# 035 - Windows CI red: report tests expect a path with `/` - Eval

## Setup

Branch with Actions enabled (Windows runner needed; no Windows machine here).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | push branch, job `Test (windows-2025)` | `report.rs` all passed, job green |
| C2 | R1 | negative | wrong path in the expected line (other file name) | test fails on every OS |
| C3 | R2 | positive | `TC-035-n` in test comment, `docs/TEST_CHANGES.md`, `SUMMARY.md`, board, commit | all five present (only if the test changes) |
| C4 | R2 | negative | copy of `docs/TEST_CHANGES.md` without the row, `grep -c TC-035` | 0 |

## Required tests

- `cargo test --release --locked -p studio-core --test report`
- All fast tests.

## Done when

- All checks pass, link to green Windows run in `SUMMARY.md`.
