# 064 - A run without firmware shows an old lohuwika-emu state - Eval

## Setup

Commands from `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | emu missing, run with firmware, emu there, "Check again", run without firmware | shown state `Compatible`, the run starts |
| C2 | R1 | negative | run without firmware, no lohuwika-emu | `RunControl::emu_status` is `None`, shown state `NotFound` as before the run |
| C3 | R2 | positive | emu missing, "Check again", emu there, run with firmware | shown state `Compatible` |
| C4 | R2 | negative | emu there, then missing, run with firmware | `STU080`, shown state `NotFound` |


## Required tests

- `studio-core/tests/cosim.rs`, `studio-app/tests/gui/firmware.rs`


## Done when

- All checks and required tests pass.
