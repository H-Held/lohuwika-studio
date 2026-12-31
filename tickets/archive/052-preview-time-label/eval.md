# 052 - Stimulus preview: time label always starts at 0 - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `steps 1:5 2:6` without default | label `1 .. 2.5 s` (format of `format_value`) |
| C2 | R2 | positive | `ramp 0 5 0 1` | label as now |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
