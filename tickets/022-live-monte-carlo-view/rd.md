# 022 - Live Monte Carlo and layout view

- Status: in-progress
- Difficulty: medium (reads the live stream; histograms and tables that update without blocking the GUI)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/022-live-monte-carlo-view
- Merge into: dev
- Needs: none (studio#004, LoHuWiKa#112 done)
- Related: LoHuWiKa#113 (live while placing), studio#021 (report view), studio#041 (layout part, split off)
- Decision: none
- Version impact: Y

## Goal

Henry wants to watch Monte Carlo results grow while simulating, and see
layout check results while placing, inside Studio.

## Requirements

- R1: Panel "Live": start a Monte Carlo run (`--mc <n> --live tcp:...`) or
  attach to a running `lohuwika live` stream (LoHuWiKa#113). The attach to
  `lohuwika live` moved to studio#041 (2026-12-26).
- R2: Per measurement a histogram (20 bins), min/max/mean/σ, yield as a
  number and bar, list of the 10 worst runs; click on a run opens its
  waveform (studio#008 when present).
- R3: Layout lines (113): table per check with the changed items
  highlighted for 2 s. Moved to studio#041 (2026-12-26).
- R4: Updates at most 10 times per second; the GUI stays responsive
  (frame time < 50 ms while 1000 runs stream).
- R5: Lines with an older `board_rev` than shown are ignored.

## Edge cases and errors

- Stream disconnects: status `STU220` `live stream ended: <reason>`, last state stays visible.
- Unknown `live_version`: `STU221` `live stream version <v> not supported (need 1)`, nothing shown.

## Affected areas

- `crates/studio-app`, `crates/studio-core` (stream client), tests, `CHANGELOG.md`.

## Out of scope

- The KiCad panel (eda#007).

## Decisions and assumptions

- 2026-12-11: STU220 to STU229 reserved (assumed).
- 2026-12-26: R3 and the attach to `lohuwika live` (R1) moved to studio#041, blocked on LoHuWiKa#113. Reason: LoHuWiKa#113 is not on LoHuWiKa `dev`, so `lohuwika live` and its `layout` lines do not exist yet. LoHuWiKa#112 is enough for the rest (coordinator).
