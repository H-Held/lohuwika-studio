# 044 - Live panel: disabled start says "Select a case first" also while running - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test live`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | no case selected | button disabled, hover text `Select a case first` |
| C2 | R2 | negative | case selected, analysis running (fake engine) | hover text is not `Select a case first` (fails before the fix) |
| C3 | R3 | negative | case selected, engine `Incompatible` (fake prober) | hover text is not `Select a case first`; names the engine |
| C4 | R4 | positive | unit test of the reason function | exact text for each of the three cases |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test live`

## Done when

- All checks and required tests pass.
