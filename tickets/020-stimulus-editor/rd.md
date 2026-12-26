# 020 - Device and stimulus editor

- Status: blocked
- Difficulty: hard (all stimulus modes, round trip into the project sidecar file without changing other content)
- Task: S4
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/020-stimulus-editor
- Merge into: dev
- Needs: LoHuWiKa INT-09 rest: sidecar keys for off-board devices, stimuli and sweep/tolerance setup, with validator (LoHuWiKa ticket to be created)
- Related: LoHuWiKa#062/063 (sweeps and Monte Carlo setup), LoHuWiKa#104 (interference sources as stimuli)
- Decision: none
- Version impact: Y

## Goal

Set up what drives a circuit (supplies, loads, sensors, interference) in the
GUI instead of editing files by hand.

## Requirements

- R1: Panel "Stimuli": list of off-board devices on connectors from the
  project sidecar; add, remove, edit.
- R2: Modes: constant, steps, ramp, curve (table), sine, profile, random
  (seeded), and the interference sources of LoHuWiKa#104 when present; each
  with a preview plot.
- R3: Sweep and Monte Carlo setup for `.step`/tolerance runs.
- R4: Round trip: edit, save, reload gives an identical file; unknown keys
  in the sidecar stay unchanged.

## Edge cases and errors

- Sidecar with a syntax error: `STU200` `cannot read '<file>': <line>:<col>: <reason>`, editor read-only.
- Invalid value (for example negative duration): field error from the LoHuWiKa validator, save disabled.

## Affected areas

- `crates/studio-app`, `crates/studio-core` (sidecar model), tests, `CHANGELOG.md`.

## Out of scope

- Simulation run itself (004).

## Decisions and assumptions

- 2026-12-11: STU200 to STU209 reserved (assumed).
- 2026-12-26: blocked again. LoHuWiKa dev has no sidecar keys for devices, stimuli or sweeps (INT-09 in progress; #012 stimuli are netlist `.stim` lines). Studio must not invent the format. Evidence: PROGRESS.md on branch ticket/020-stimulus-editor (cc8c1ab).
