# 045 - Windows CI red: `tests/live.rs` crashes - Eval

## Setup

Branch with Actions enabled (Windows runner needed; no Windows machine here).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | push branch, job `Test (windows-2025)` | `live.rs` `test result: ok. 7 passed` (or more), job green |
| C2 | R1 | negative | the fix reverted on a temporary branch | Windows job red again at `live.rs` |
| C3 | R2 | positive | `TC-045-n` in test comment, `docs/TEST_CHANGES.md`, `SUMMARY.md`, board, commit | all five present (only if a test changes) |
| C4 | R2 | negative | copy of `docs/TEST_CHANGES.md` without the row, `grep -c TC-045` | 0 |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test live`
- All fast tests.

## Done when

- All checks pass, link to green Windows run in `SUMMARY.md`.
