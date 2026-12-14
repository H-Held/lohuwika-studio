# Ticket board

Last updated: 2026-12-14. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 005 | [Live progress bar with pattern and cache status](005-progress-display/rd.md) | blocked | hard | - | dev | studio#004: runner on `dev`; LoHuWiKa#019: `--progress=json` |
| 006 | [CPU core slider, per project](006-core-slider/rd.md) | blocked | medium | - | dev | studio#004: runner on `dev`; LoHuWiKa#008: `--threads` on LoHuWiKa `dev` |
| 007 | [Version compatibility check LoHuWiKa and emu](007-compat-check/rd.md) | blocked | hard | - | dev | LoHuWiKa#020: `--version --json` (ready); emu#003: `--version --json` (ready since LoHuWiKa#004 merged); studio#004: runner on `dev` |
| 009 | [Start lohuwika-emu with a run, firmware co-simulation from Studio](009-emu-process/rd.md) | blocked | hard | - | dev | studio#004 (runner on `dev`); studio#007 (compat check on `dev`); LoHuWiKa#057 (`--cosim` on LoHuWiKa `dev`) |
| 010 | [Pin and UART view for firmware runs](010-pin-uart-view/rd.md) | blocked | medium | - | dev | studio#008 (done); studio#009 (events file per run) |
| 011 | [ESP32 example in Studio and product acceptance test](011-esp32-example-acceptance/rd.md) | blocked | medium | - | dev | studio#010 (pin and UART view on `dev`); LoHuWiKa#058 (example files on LoHuWiKa `dev`) |
| 012 | [Live edit: change part values while the simulation runs](012-live-edit/rd.md) | blocked | hard | - | dev | LoHuWiKa#074 (`lohuwika session` on LoHuWiKa `dev`); studio#008 (done) |
| 019 | [Test runner view: project tests, results, jump to the failing time](019-test-runner-view/rd.md) | blocked | medium | - | dev | LoHuWiKa#141 (`lohuwika test` on LoHuWiKa `dev`) |
| 020 | [Device and stimulus editor](020-stimulus-editor/rd.md) | blocked | hard | - | dev | LoHuWiKa#012 |
| 021 | [Report view: choose checks, export PDF, regenerate automatically](021-report-view/rd.md) | blocked | medium | - | dev | studio#004, LoHuWiKa#096 |
| 022 | [Live Monte Carlo and layout view](022-live-monte-carlo-view/rd.md) | blocked | medium | - | dev | studio#004, LoHuWiKa#112 |
| 031 | [Check results: cursor to the time of every measurement (report 1.1)](031-checks-cursor-report-time/rd.md) | in-progress | easy | DennisPockrandt | dev | LoHuWiKa#142 (done) |

## Releases

Open release: **0.1.0** ([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
"Must" tickets (critical path first), then any `ready` ticket.

- 0.1.0 Must: **004 → 008**, 007, 013, 015, 016. Nice: 014, 003.
- 0.2.0 Must: **009 → 010 → 011**. Nice: 012, 014.
- Later: 005, 006, 012.

## Can start now

- 025 to 027: found by cleanup 024 (2026-12-14), `Needs: none`.
- 023: test bug found by the ultrasonic board simulation (Lucas, 2026-12-11), `Needs: none`.
- 018: Henry's request of 2026-12-11 (library browser and editor).
- 003, 004: studio#002 merged on 2026-12-07.

## Waiting (and why)

- 022: needs 004 and LoHuWiKa#112 (live stream) (Henry, 2026-12-11).
- 019: needs LoHuWiKa#141 (`lohuwika test`) on LoHuWiKa `dev` (Henry, 2026-12-14). 020: needs LoHuWiKa#012 (stimulus modes). 021: needs
  004 and LoHuWiKa#096 (PDF report) (all Henry, 2026-12-11).
- 005: needs 004 and LoHuWiKa#019 (progress JSON with patterns and cache).
  The LoHuWiKa ticket number is a placeholder, Henry replaces it.
- 006: needs 004 and LoHuWiKa#008 (`--threads`). LoHuWiKa#008 itself waits for
  LoHuWiKa#006 (sparse LU).
- 007: needs LoHuWiKa#020 and emu#003 (both ready) and 004.

LoHuWiKa#002 is done (2026-12-02). New feature tickets need no `Needs: LoHuWiKa#002`.
- 011: needs 010 and LoHuWiKa#058.
- 012: needs LoHuWiKa#074 and 008. 014: needs LoHuWiKa#055 and 008.
- Release plan 0.1.0: LoHuWiKa `docs/RELEASE_0.1.0.md` (Henry, 2026-12-09).

## Stale locks

None.

## Open decisions

- `decisions/open/2026-12-15-029-wall-time-ci-step.md`: own CI step for the wall-time redraw test (blocks nothing).

## Test changes

Entries stay after archiving.

- 007 will change `crates/studio-core/tests/about.rs` (expected engine line
  depends on probe state). Row in `docs/TEST_CHANGES.md` comes with that ticket.
- 023: TC-023-1 to TC-023-3, read-only save/write tests skip as root (probe
  first, `skipped: file writable (root?)`). Rows in `docs/TEST_CHANGES.md`.
- 028: TC-028-1, `waveform_cursor_delta_and_frequency` expects `1/Δt = 1.000 kHz` (SI format). Row in `docs/TEST_CHANGES.md`.
- 029: TC-029-1, redraw test measures CPU time of the drawing thread (limit 16 ms kept); wall time as `speed_slow::waveform_redraw_wall_time`. Row in `docs/TEST_CHANGES.md`.
