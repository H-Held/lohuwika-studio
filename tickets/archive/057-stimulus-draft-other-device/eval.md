# 057 - Stimulus editor: a draft form stays after device removal, reload or project change - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | two devices with the same drive and text; gap in device 0; remove device 0 | new device 0 shows its file text, no gap note; failed before the fix |
| C2 | R1 | negative | gap, then "Reload"; gap, then another project with the same text | no gap note |
| C3 | R2 | positive | gap, then an edit of another device | gap note and draft stay |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
