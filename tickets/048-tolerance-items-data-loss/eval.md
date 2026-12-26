# 048 - Stimulus editor: a tolerance edit deletes `[[tolerance.items]]` written as array of tables - Eval

## Setup

`cargo test --release --locked -p studio-core --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `[[tolerance.items]]` with one item, change runs | `STU206` `tolerance.items`; file unchanged; item still in the text |
| C2 | R1 | negative | `items = ["x", { type = "r", percent = 1 }]`, change seed | `STU206`; file unchanged |
| C3 | R2 | positive | `items = [ { type = "r", percent = 1 } ]`, change runs | written; item and its unknown keys stay |
| C4 | R3 | negative | refused change with new runs and seed | `n` and `seed` keep their old text |

## Required tests

- `cargo test --release --locked -p studio-core --test stimuli`

## Done when

- All checks and required tests pass.
