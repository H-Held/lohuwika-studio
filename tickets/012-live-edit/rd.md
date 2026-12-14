# 012 - Live edit: change part values while the simulation runs

- Status: blocked
- Difficulty: hard (session process, streaming curves, controls)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/012-live-edit
- Merge into: dev
- Needs: LoHuWiKa#074 (`lohuwika session` on LoHuWiKa `dev`); studio#008 (waveform view on `dev`)
- Related: studio#005
- Decision: none
- Version impact: Y

## Goal

Turn a value (resistor, potentiometer, source) with a slider while the
circuit runs and see the curve react.

## Requirements

- R1: "Live" run mode starts `lohuwika session` (LoHuWiKa#074) and advances in
  steps of a user-set time window (default 10 ms simulated per frame batch).
- R2: Slider per chosen element parameter (min, max, log/linear); release or
  drag sends `set_param`. Curve shows the change from the reply time on.
- R3: Pause, resume, speed (simulated time per real second: 1 ms, 10 ms, 100 ms, 1 s).
- R4: Stop ends the session process within 1 s.

## Edge cases and errors

- Session reports an error: `STU110: live session error: <E-code and text>`, live run paused, values kept.
- Session process ends unexpectedly: `STU111: live session ended (exit <code>)`, no process left.
- LoHuWiKa without `session` (old version): compat check text of studio#007.

## Affected areas

- `crates/studio-core/` (session client), `crates/studio-app/` (live mode UI), tests with fake session, `CHANGELOG.md`.

## Out of scope

- Live firmware co-simulation (later, needs session + cosim).

## Decisions and assumptions

- 2026-12-09: Error codes STU110–STU119 (assumed).
