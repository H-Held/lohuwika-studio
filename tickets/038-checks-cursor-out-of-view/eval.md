# 038 - Check results: click on a time outside the zoomed view shows no cursor - Eval

## Setup

`cargo test --release --locked -p lohuwika-studio --test checks`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | zoom to the first 10 % of a result, click a check with a time at 80 % | shown range contains the time, cursor 1 at the time (fails before the fix) |
| C2 | R2 | negative | time inside the shown range | range unchanged, cursor 1 at the time |
| C3 | R1 | negative | measurement without a time | range and cursors unchanged |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test checks`

## Done when

- All checks and required tests pass.
