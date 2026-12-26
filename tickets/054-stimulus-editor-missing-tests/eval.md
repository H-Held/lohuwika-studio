# 054 - Stimulus editor: missing tests found by cleanup 047 - Eval

## Setup

`cargo test --release --locked -p studio-core --test stimuli`, `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `sweep = { param = "x" }`, add a sweep | `STU206` `sweep`, file unchanged |
| C2 | R2 | negative | each error case | exact code and message |
| C3 | R3 | positive | reload after `STU205`; library folders | text of the file; libraries found |
| C4 | R4 | positive | part with a drive default | preview starts at that default |
| C5 | R5 | positive | device with two drives, one with a stimulus | field shows the other drive |

## Required tests

- `cargo test --release --locked -p studio-core --test stimuli`, `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
