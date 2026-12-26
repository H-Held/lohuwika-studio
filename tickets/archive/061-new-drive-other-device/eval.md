# 061 - Stimulus editor: the typed drive name stays with the device index after removal, reload or project change - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | devices `a`, `b`; type `foo` as drive of `a`; remove `a` | the drive field of `b` is empty (or its own pre-filled drive); failed before the fix |
| C2 | R1 | negative | library part with drives; remove the first device | every later device shows the first free drive of its own part |
| C3 | R1 | negative | type a drive name, then "Reload"; again, then another project | the field is empty or pre-filled for its own part |
| C4 | R2 | positive | type a drive name for `b`, remove `a` | `b` still shows the typed name |
| C5 | R2 | positive | type a drive name, then edit another field | the typed name stays |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test stimuli`

## Done when

- All checks and required tests pass.
