# 008 - Waveform viewer (oscilloscope view of run results)

- Status: blocked
- Difficulty: hard (large data sets at 60 fps, decimation, cursors, GUI tests)
- Task: S1 (part: show results)
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/008-waveform-viewer
- Merge into: dev
- Needs: studio#004 (runner and result files on `dev`)
- Related: studio#010 (pin rows in the same view), studio#014, MSpice#055
- Decision: none
- Version impact: Y

## Goal

Product acceptance: "Waveforms are visible". Show the result CSV of a run as
oscilloscope view with zoom, cursors and signal selection.

## Requirements

- R1: After a run (or via "Open result"), the result CSV of `mspice run` is
  read and shown; signal list with checkboxes, first 4 node voltages on by default.
- R2: Plot with time axis and units, one or more stacked panes, zoom by wheel
  and box, pan by drag, "fit all".
- R3: Two cursors: time and value of each shown signal at the cursor, Δt and
  1/Δt.
- R4: 20 signals × 1 000 000 points: redraw < 16 ms on the reference machine
  (min/max decimation per pixel column).
- R5: Values shown are the CSV values: cursor value equals CSV row value
  (nearest sample, no smoothing).
- R6: Export of the view as PNG.

## Edge cases and errors

- CSV not readable or header missing: `STU070: result <file> cannot be read: <reason>`, view empty, other panes unaffected.
- Non-numeric value in a row: `STU071: result <file> line <n>: not a number '<text>'`, rows before stay shown.
- Empty result (header only): text `no data in result`.
- PNG export fails: `STU072: cannot write <path>: <reason>`.

## Affected areas

- `crates/studio-core/` (result reader, decimation), `crates/studio-app/` (view), tests in both, `CHANGELOG.md`.

## Out of scope

- Pins and UART (studio#010). FFT view. Live update during run (studio#005, studio#012).

## Decisions and assumptions

- 2026-12-09: Plot with `egui_plot` matching the pinned egui version, or own painter; builder decides, `THIRD_PARTY.md` entry (assumed).
