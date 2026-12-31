# 063 - Live edit: a slider keeps the old value when the netlist changed

- Status: in-progress
- Difficulty: easy (values of the sliders are not read again at the start)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#062)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/063-slider-old-netlist-value
- Merge into: dev
- Needs: none
- Related: 012, 062
- Decision: none
- Version impact: Z (bug fix)

## Goal

The slider and the run must have the same value. Found in cleanup studio#062, shown with a scratch test (not committed): slider for `R1 r` = 1000,
then `R1` is set to `2k` in the netlist, "Start live". The run uses 2000, the slider shows 1000.


## Requirements

- R1: "Start live" reads the elements of the netlist again. A slider the user did not move takes the new value and new limits.
- R2: A slider the user moved keeps its value. It is sent to the run when it differs from the new value of the netlist.
- R3: A slider whose element is gone, or has no plain number any more, is removed.


## Edge cases and errors

- The netlist did not change: sliders, their limits and `log` stay as they are.
- The netlist cannot be read: the sliders stay; the session gives the error of the start.


## Affected areas

- `crates/studio-core/src/live_edit.rs`, `crates/studio-app/src/live_edit_panel.rs`, their tests, `docs/LIVE_EDIT.md`, `CHANGELOG.md`.


## Out of scope

- A change of the netlist while the run goes on: it counts from the next start, as now.


## Decisions and assumptions

- 2026-12-31: the moved value wins over the netlist: `docs/LIVE_EDIT.md` says that the next start uses the values of the sliders (assumed).
