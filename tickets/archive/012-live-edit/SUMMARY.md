# 012 - Summary

## Result

The panel "Live edit" runs a netlist with the LoHuWiKa command `session` and changes part values while the simulation runs. Sliders and number fields
set a value, the waveform goes on from the state before. Errors `STU110` (no session) and `STU111` (session ended). Docs: `docs/LIVE_EDIT.md`.
Version impact: Y.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | "step" is the longest simulated time of one `advance`; at low speed the steps are shorter | simulated time follows the clock, and a change takes effect soon |
| 2026-12-31 | own panel "Live edit", not a mode of the panel "Live" | "Live" shows `lohuwika live`, another program with another stream |
| 2026-12-31 | a value is sent on release of the slider or after typing | every position on the way would be a change of the circuit |
| 2026-12-31 | on a rejected value the slider goes back and the run pauses | the panel must show the value that the engine uses |
| 2026-12-31 | "Stop" ends the process | an engine in a long step does not read its input |
| 2026-12-31 | at most 1,000,000 values are kept, the oldest go first | memory of the panel stays limited |
| 2026-12-31 | when the engine lags more than 0.25 s, the clock waits for it | no queue of old steps |
| 2026-12-31 | sliders only for elements with a plain number at the top level of the netlist | an expression or a subcircuit has no single value to change |

## Tests

| Command | Result |
|---|---|
| `scripts/full-test.sh -j 3` at `2c9a8155` (Linux, local) | full run: ok; 641 passed, 0 failed, 15 ignored |
| ignored core test with the real engine (LoHuWiKa dev with cleanup 383) | ok; also in the CI job with the real engine |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check`, `cargo deny check` | ok |
| CI at `2c9a8155` | 52913226344: Linux, Windows, macOS, real engine, cargo deny: success |

16 core tests (`live_edit.rs`) and 7 GUI tests, positive and negative. The panel was also checked by picture with the real engine.

## Test changes

TC-012-1: `highlight_ends_after_2_s` (studio#041) depended on how many updates the recorded lines arrive in; red once on macOS in CI run 52911547576.
Row in `docs/TEST_CHANGES.md`.

## Open points

- An older LoHuWiKa without `session` ends as `STU111` with its last stderr line.
- Not tried by hand in a real window or on Windows. No run of several hours; the memory of the engine grows until the run ends.
- Last complete progress: commit `2c9a8155`.
