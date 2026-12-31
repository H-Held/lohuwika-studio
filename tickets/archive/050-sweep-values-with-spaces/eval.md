# 050 - Stimulus editor: list sweep splits string values with spaces - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `values = ["1 k", "2 k"]`, add a third value | `["1 k", "2 k", <new>]` |
| C2 | R2 | positive | `values = [1, 2, 3]`, change 2 to 4 | `[1, 4, 3]` |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
