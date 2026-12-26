# 051 - Stimulus editor: a dead check thread never shows STU202 and leaves the check copy - Eval

## Setup

`cargo test --release --locked -p studio-core --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | checker that panics | `current_check` gives `STU202` with the text above |
| C2 | R2 | negative | checker that panics | no `.studio-check-*` file left in the folder |
| C3 | R3 | positive | normal fake checker | same problems as before; copy removed |

## Required tests

- `cargo test --release --locked -p studio-core --test stimuli`

## Done when

- All checks and required tests pass.
