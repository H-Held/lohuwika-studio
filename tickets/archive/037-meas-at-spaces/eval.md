# 037 - Check times: at with more than one space or a tab is not found - Eval

## Setup

`cargo test --release --locked -p studio-core --test run_report`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `measure_times` with `at  =  3m` and with tabs | `[("x", 3e-3)]` (fails before the fix) |
| C2 | R2 | positive | `at=3m`, `at = 3m` | `[("x", 3e-3)]` |
| C3 | R1 | negative | `at =` without a value | `[]` |

## Required tests

- `cargo test --release --locked -p studio-core --test run_report`

## Done when

- All checks and required tests pass.
