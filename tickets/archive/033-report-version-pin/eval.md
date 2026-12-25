# 033 - Engine test pins report 1.1, LoHuWiKa dev writes 1.4 - Eval

## Setup

LoHuWiKa `dev` built: `cargo build --release --locked -p lohuwika-cli`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `LOHUWIKA_BIN=<lohuwika> cargo test --release -p studio-core --test run_report -- --ignored` | 2 passed |
| C2 | R1 | negative | same, with a wrapper engine that rewrites `report_version` to `"1.0"` | `needs_engine_report_1_1` fails |
| C3 | R1 | negative | same, wrapper rewrites a measurement time | `needs_engine_report_1_1` fails |
| C4 | R2 | positive | `TC-033-1` in test comment, `docs/TEST_CHANGES.md`, `SUMMARY.md`, board, commit trailer | all five present |
| C5 | R2 | negative | `grep -c TC-033-1` on a copy of `docs/TEST_CHANGES.md` without the row | 0, check fails |

## Required tests

- `cargo test --release -p studio-core --test run_report -- --ignored` with LoHuWiKa `dev`.
- All fast tests.

## Done when

- All checks and required tests pass.
