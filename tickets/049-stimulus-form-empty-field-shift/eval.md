# 049 - Stimulus editor: clearing a middle field moves the later values left - Eval

## Setup

`cargo test --release --locked -p studio-core --test stimuli`, `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `ramp 0 5 0 1`, clear "to", next frame | from 0, start 0, end 1 unchanged in their fields |
| C2 | R1 | negative | `random 8 2 1 seed=7`, clear mean | sigma 2 and bandwidth 1 stay in their fields |
| C3 | R2 | positive | every mode with all fields filled | same text as before the change |

## Required tests

- `cargo test --release --locked -p studio-core --test stimuli`, `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
