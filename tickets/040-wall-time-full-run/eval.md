# 040 - Wall-time redraw test fails in local full runs under load - Eval

## Setup

The documented full-run command of `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | full run while a second `cargo build --release` runs | all tests pass; the wall-time test ran alone |
| C2 | R1 | negative | full run with a 20 ms sleep per frame in the wall-time path (temporary, not committed) | full run red |
| C3 | R2 | negative | full run without the separate wall-time step | skip check reports the missing test |

## Required tests

- `cargo test --release --locked -p lohuwika-studio --test gui -- speed_slow::waveform_redraw_wall_time --test-threads=1`

## Done when

- All checks and required tests pass.
