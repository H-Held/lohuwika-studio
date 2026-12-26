# 043 - Run test race: a short fake run can end before the first poll - Eval

## Setup

`cargo test --release --locked -p studio-core --test run --test progress`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | run `run_after_finish` 20 times while a release build runs in parallel | 20 of 20 pass |
| C2 | R2 | negative | temporary change: `CliRunner::start` returns `STU032` for a second start (not committed) | `run_after_finish` fails |
| C3 | R3 | positive | `progress::new_engine_no_error`, `run::fake_runs_ok` under the same load | pass, or fixed the same way |
| C4 | R1 | negative | `git diff` of the ticket | no change in `crates/studio-core/src/` |

## Required tests

- `cargo test --release --locked -p studio-core --test run --test progress`

## Done when

- All checks and required tests pass.
