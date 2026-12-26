# 041 - Live layout view: `lohuwika live` in the Live panel

- Status: blocked
- Difficulty: medium (new line kind, highlight timing, check against a program that is not on LoHuWiKa `dev` yet)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/041-live-layout-view
- Merge into: dev
- Needs: LoHuWiKa#113 (`lohuwika live` with `layout` and `board_rev` lines on LoHuWiKa `dev`); studio#022 (Live panel on `dev`)
- Related: studio#022 (split from it), eda#007 (panel in KiCad)
- Decision: none
- Version impact: Y

## Goal

Henry wants to see layout check results while placing, inside Studio. Split
from studio#022 on 2026-12-26: LoHuWiKa#113 was not on LoHuWiKa `dev`, so
the format of its lines was not fixed yet.

## Requirements

- R1 (022 R1, second half): the Live panel attaches to a running
  `lohuwika live` stream (the port of its `--live tcp:...`). Its `mc_run` and
  `mc_stats` lines show as in studio#022, its `board_rev` rule included.
- R2 (022 R3): `layout` lines: table per check with the changed items
  highlighted for 2 s.
- R3: an `error` line of `lohuwika live` (E1420) shows as a status line; the
  view keeps the last state and goes on.

## Edge cases and errors

- `layout` line for an unknown check: row added with the check name, no crash.
- Codes: STU220 to STU229 (studio#022). New codes from the free ones of this range.

## Affected areas

- `crates/studio-core/src/live.rs`, `crates/studio-app/src/live_panel.rs`, tests, `CHANGELOG.md`.

## Out of scope

- The KiCad panel (eda#007). Starting `lohuwika live` from Studio.

## Decisions and assumptions

- 2026-12-26: split from studio#022, because LoHuWiKa#113 is in progress on LoHuWiKa and its line format may still change (coordinator).
