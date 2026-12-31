# 063 - Live edit: a slider keeps the old value when the netlist changed - Eval

## Setup

Commands from `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | slider `R1 r` = 1000, netlist to `2k`, "Start live" | slider and run have 2000, limits 200 to 20000, no `set_param` |
| C2 | R1 | negative | slider with changed limits, same netlist, "Start live" | value and limits unchanged |
| C3 | R2 | positive | slider moved to 3000, netlist to `2k`, "Start live" | slider 3000, one `set_param` with 3000 |
| C4 | R2 | negative | slider moved to 2000, netlist to `2k`, "Start live" | slider 2000, no `set_param` |
| C5 | R3 | positive | `R1` removed from the netlist, "Start live" | no slider for `R1`, the others stay, the run goes on |
| C6 | R3 | negative | netlist file missing, "Start live" | sliders stay |


## Required tests

- `studio-core/tests/live_edit.rs`, `studio-app/tests/live_edit.rs`


## Done when

- All checks and required tests pass.
