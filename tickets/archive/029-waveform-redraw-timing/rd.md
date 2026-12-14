# 029 - Waveform redraw test fails on a busy machine

- Status: done
- Difficulty: easy (test method, once decided)
- Task: none
- Requested by: DennisPockrandt (2026-12-14)
- Locked by: none
- Base: dev
- Branch: ticket/029-waveform-redraw-timing
- Merge into: dev
- Needs: none
- Related: 008 (C4), 013, 025, 026, 027, 028
- Decision: decisions/closed/2026-12-14-029-redraw-timing.md
- Version impact: none

## Goal

`waveform::speed_medium::waveform_redraw_20_signals_1e6_points` (008 C4:
frame time < 16 ms, median of 50, wall time) fails whenever other builds
run on the same machine: 18 to 39.6 ms at load average 13 to 42 (local
runs of 013, 025, 026, 027, 028 on 2026-12-14). Alone it passes (5.9 to
13.4 ms). CI has not failed on it yet. A test that fails by load hides
real faults.

## Requirements

- R1: C4 test measures CPU time of the drawing thread, limit 16 ms,
  median of 50. Stable on a busy machine. Fails when a 20 ms busy loop per
  frame is added (not a sleep: a sleep uses no CPU time).
- R2: Wall-time measurement kept as its own test in `speed_slow`, limit
  16 ms, median of 50. Fails with an added 20 ms sleep per frame.
- R3: Comment at the R1 test: drawing is single-threaded today; worker
  threads in drawing need their CPU time counted too.
- R4: Test change recorded: TC entry in `docs/TEST_CHANGES.md`, board, commit
  trailer. Limit not loosened. Thread-time call per OS (Linux, Windows,
  macOS).

## Affected areas

- `crates/studio-app/tests/gui/waveform.rs` (C4 test), docs/TESTING.md.
- `crates/studio-app/Cargo.toml`, `Cargo.lock`, `THIRD_PARTY.md`: test-only
  dependency `cpu-time` (thread CPU time per OS).

## Out of scope

- Redraw code.
