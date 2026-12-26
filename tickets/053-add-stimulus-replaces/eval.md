# 053 - Stimulus editor: "Add stimulus" replaces an existing stimulus without asking - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | device with `stimulus = { en = "ramp 0 5 0 1" }`, type `en`, click "Add stimulus" | stimulus stays `ramp 0 5 0 1` |
| C2 | R2 | positive | free drive, click "Add stimulus" | `constant 0` added |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
