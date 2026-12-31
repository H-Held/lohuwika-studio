# 012 - Live edit - Eval

## Setup

`cargo build --release --locked`. Fake session program; real `lohuwika session` for C6.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | start live with fake session | `load` then repeated `advance` sent |
| C2 | R2 | positive | move slider R1 to 2k | `set_param R1 r 2000` sent once on release |
| C3 | R3 | positive | speed 10 ms | simulated time grows 10 ms ±10 % per real second |
| C4 | R4 | positive | Stop | session process gone within 1 s |
| C5 | R2 | negative | fake replies error `-32003` | `STU110: live session error: E1112: ...`, paused |
| C6 | R2 | positive | real session, RC, R1 1k → 2k at 5 ms | curve τ changes at 5 ms (values as LoHuWiKa#074 C3) |
| C7 | R4 | negative | fake session exits | `STU111: live session ended (exit 1)`, no process left |
| C8 | R1 | negative | time window 0 | input rejected, minimum 1 ms shown |
| C9 | R3 | negative | pause | no `advance` sent for 2 s |

## Required tests

- `all`

## Done when

- All checks pass.
