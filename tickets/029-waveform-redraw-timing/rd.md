# 029 - Waveform redraw test fails on a busy machine

- Status: blocked
- Difficulty: easy (test method, once decided)
- Task: none
- Requested by: DennisPockrandt (2026-12-14)
- Locked by: none
- Base: dev
- Branch: ticket/029-waveform-redraw-timing
- Merge into: dev
- Needs: decision `decisions/open/2026-12-14-029-redraw-timing.md`
- Related: 008 (C4), 013, 025, 026, 027, 028
- Decision: decisions/open/2026-12-14-029-redraw-timing.md
- Version impact: none

## Goal

`waveform::speed_medium::waveform_redraw_20_signals_1e6_points` (008 C4:
frame time < 16 ms, median of 50, wall time) fails whenever other builds
run on the same machine: 18 to 39.6 ms at load average 13 to 42 (local
runs of 013, 025, 026, 027, 028 on 2026-12-14). Alone it passes (5.9 to
13.4 ms). CI has not failed on it yet. A test that fails by load hides
real faults.

## Requirements

- R1: As decided (see decision file): the test is stable on a busy
  machine and still fails when the redraw really gets slower than the
  limit (negative check: an added 20 ms sleep per frame fails it).

## Affected areas

- `crates/studio-app/tests/gui/waveform.rs` (C4 test), docs/TESTING.md.

## Out of scope

- Redraw code.
