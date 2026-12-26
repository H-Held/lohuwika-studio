# 038 - Check results: click on a time outside the zoomed view shows no cursor

- Status: in-progress
- Difficulty: easy (GUI hook, logic exists)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#034)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/038-checks-cursor-out-of-view
- Merge into: dev
- Needs: none
- Related: 014, 019, 031, 034
- Decision: none
- Version impact: Z (bug fix)

## Goal

A click on a check row puts cursor 1 at the time of the measurement
(studio#014, #031). If the waveform view is zoomed to another part of the
run, the cursor is outside the shown range and the user sees nothing. The
test runner view (studio#019) uses `WaveformPanel::focus`, which also zooms
around the time.

Found by cleanup studio#034 (finding F10).
`crates/studio-app/src/checks.rs` calls only `view.set_cursor(0, Some(t))`.

## Requirements

- R1: click on a check row whose time is outside the shown range: the range
  moves so that the time is shown, cursor 1 at the time.
- R2: time inside the shown range: range unchanged, cursor 1 at the time
  (today's behaviour).

## Edge cases and errors

- Measurement without a time: nothing moves, `NO_TIME` hover text unchanged.

## Affected areas

- `crates/studio-app/src/checks.rs`, `crates/studio-app/src/waveform.rs`,
  `crates/studio-app/tests/checks.rs`, `CHANGELOG.md`.

## Out of scope

- Behaviour of the test runner view.

## Decisions and assumptions

- 2026-12-26: found in cleanup studio#034 by reading the code. Pan without a
  zoom change (R2 keeps the range when it already shows the time) is
  assumed; the builder may choose `focus` instead and record it.
