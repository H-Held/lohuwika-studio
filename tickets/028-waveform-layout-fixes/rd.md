# 028 - Waveform panel: cut-off cursor table and axis label, long 1/Δt, early result entry

- Status: in-progress
- Difficulty: easy (layout and number format in the app)
- Task: none
- Requested by: DennisPockrandt (seen in the 013 screenshots, 2026-12-14)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/028-waveform-layout-fixes
- Merge into: dev
- Needs: none
- Related: 008, 013, 004
- Decision: none
- Version impact: Z

## Goal

The screenshots of 013 (1600 x 1000) show four small faults in the
waveform panel and the run panel.

## Requirements

- R1: The cursor value table is fully visible or scrolls: at 1600 x 1000
  with 4 signals on, every row of the table can be reached.
- R2: The last time-axis label is not cut at the right edge (shifted
  inside the plot area).
- R3: `1/Δt` prints with 4 significant digits and a unit prefix
  (`666.7 Hz`, `1.500 kHz`), as the other cursor values.
- R4: While a run is going, its result file is not listed under
  "Results"; it appears when the run has finished.

## Edge cases and errors

- Δt = 0: `1/Δt = -` (no `inf`).
- Stopped run: the partial result file appears after Stop, as today.

## Affected areas

- `crates/studio-app/src/waveform.rs`, `crates/studio-app/src/lib.rs`
  (results list), GUI tests, `docs/img/` (regenerate with
  `scripts/screenshots.sh`).

## Out of scope

- New waveform features.
