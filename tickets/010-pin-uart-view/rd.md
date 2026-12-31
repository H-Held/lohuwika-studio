# 010 - Pin and UART view for firmware runs

- Status: blocked
- Difficulty: medium (reads `--events` file, digital rows, text console)
- Task: S6 (part)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/010-pin-uart-view
- Merge into: dev
- Needs: studio#008 (waveform view on `dev`); studio#009 (events file per run)
- Related: LoHuWiKa#057 R7 (events format)
- Decision: none
- Version impact: Y

## Goal

Product acceptance: "pins and UART are visible". Digital pin rows under the
analog curves, UART text with time stamps.

## Requirements

- R1: Events file (LoHuWiKa#057 R7) read after the run; one digital row per pin
  (high/low with edges) in the waveform view, sharing its time axis and cursors.
  Kinds: `edge` sets the level; `pwm` draws `high_ps` active time at the start
  of each `period_ps` from `t` (`polarity` `low`: inverted; `high_ps` 0 or equal
  to `period_ps`: constant) until the next event of that pin; with `pin_n`: a
  second row with the inverse level, turn-on edges of both rows later by
  `dead_ps`; `pulses` draws its
  `[level, ps]` items once from `t`, then `idle`; `power` draws no row.
- R2: UART console pane: received and sent bytes as text, each line with time
  of its first byte; non-printable bytes as `\xNN`. Toggle hex view.
- R3: Click on a UART line moves the cursor to its time.
- R4: Pin names as in the cosim config (endpoint pin name and net).

## Edge cases and errors

- Events file missing for a firmware run: `STU090: no pin events for this run (file <path> missing)`, analog view still shown.
- Bad line in events file: `STU091: events <file> line <n>: <reason>`, earlier lines kept.

## Affected areas

- `crates/studio-core/` (events reader), `crates/studio-app/` (digital rows, console), tests, `CHANGELOG.md`.

## Out of scope

- Sending UART input from the console during a run (needs live session, LoHuWiKa#074).

## Decisions and assumptions

- 2026-12-09: Error codes STU090–STU099 (assumed).
- 2026-12-21: kinds and `value` fields as in LoHuWiKa `docs/api/cosim.md`,
  "Events file".
- 2026-12-21: `pin_n` and `dead_ps` are drawn: the protocol defines them and the goal is "pins are visible"; without them a half-bridge would show one pin only.
