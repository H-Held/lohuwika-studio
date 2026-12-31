# 064 - A run without firmware shows an old lohuwika-emu state

- Status: in-progress
- Difficulty: easy (one state is not reset)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#062)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/063-slider-old-netlist-value
- Merge into: dev
- Needs: none
- Related: 007, 009, 062
- Decision: none
- Version impact: Z (bug fix)

## Goal

The status bar and "About" must show the newest check of lohuwika-emu. Found in cleanup studio#062, shown with a scratch test (not committed):
lohuwika-emu is missing, a run with firmware ends with `STU080`. The user installs it, "Check again" shows it as compatible. Then a run without
firmware: Studio shows "not found" again, although this run checks no lohuwika-emu.


## Requirements

- R1: A run without firmware does not change the shown lohuwika-emu state.
- R2: A run with firmware shows the state of its own check, as now.


## Edge cases and errors

- The run with firmware is refused by the check of LoHuWiKa: lohuwika-emu was not checked, its shown state stays.


## Affected areas

- `crates/studio-core/src/run.rs`, tests in `studio-core/tests/cosim.rs` and `studio-app/tests/gui/firmware.rs`, `CHANGELOG.md`.


## Out of scope

- Checks, error codes and texts of studio#007 and studio#009.


## Decisions and assumptions

- 2026-12-31: `RunControl::emu_status` is the state of the last run request; `None` when that run checked no lohuwika-emu.
