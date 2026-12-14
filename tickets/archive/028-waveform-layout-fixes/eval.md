# 028 - Waveform panel fixes - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | GUI test, 1600 x 1000, 4 signals | last table row reachable (visible or after scroll) |
| C2 | R2 | positive | GUI test | last axis label rect inside the plot rect |
| C3 | R3 | positive | cursors 1.5 ms apart | text `1/Δt = 666.7 Hz` |
| C4 | R3 | negative | both cursors at the same time | text `1/Δt = -` |
| C5 | R4 | positive | fake runner, run going | result name not in "Results" |
| C6 | R4 | negative | run finished / stopped | result name listed |
| C7 | all | positive | `scripts/screenshots.sh --check` after regenerating | pictures identical on two runs |

## Required tests

- all

## Done when

- All checks pass.
