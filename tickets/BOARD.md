# Ticket board

Last updated: 2026-12-14. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 005 | [Live progress bar with pattern and cache status](005-progress-display/rd.md) | blocked | hard | - | dev | studio#004: runner on `dev`; MSpice#019: `--progress=json` |
| 006 | [CPU core slider, per project](006-core-slider/rd.md) | blocked | medium | - | dev | studio#004: runner on `dev`; MSpice#008: `--threads` on MSpice `dev` |
| 007 | [Version compatibility check MSpice and emu](007-compat-check/rd.md) | blocked | hard | - | dev | MSpice#020: `--version --json` (ready); emu#003: `--version --json` (ready since MSpice#004 merged); studio#004: runner on `dev` |
| 008 | [Waveform viewer (oscilloscope view of run results)](008-waveform-viewer/rd.md) | in-progress | hard | DennisPockrandt | dev | studio#004 (done) |
| 009 | [Start mspice-emu with a run, firmware co-simulation from Studio](009-emu-process/rd.md) | blocked | hard | - | dev | studio#004 (runner on `dev`); studio#007 (compat check on `dev`); MSpice#057 (`--cosim` on MSpice `dev`) |
| 010 | [Pin and UART view for firmware runs](010-pin-uart-view/rd.md) | blocked | medium | - | dev | studio#008 (waveform view on `dev`); studio#009 (events file per run) |
| 011 | [ESP32 example in Studio and product acceptance test](011-esp32-example-acceptance/rd.md) | blocked | medium | - | dev | studio#010 (pin and UART view on `dev`); MSpice#058 (example files on MSpice `dev`) |
| 012 | [Live edit: change part values while the simulation runs](012-live-edit/rd.md) | blocked | hard | - | dev | MSpice#074 (`mspice session` on MSpice `dev`); studio#008 (waveform view on `dev`) |
| 013 | [Screenshots, README pictures and social preview images](013-screenshots-readme/rd.md) | blocked | easy | - | dev | studio#008 (waveform view on `dev`); studio#015 (editor on `dev`) |
| 014 | [Show measurement and check results (PASS/FAIL)](014-check-results-view/rd.md) | blocked | medium | - | dev | MSpice#055 (`--report json` on MSpice `dev`); studio#008 (waveform view on `dev`) |
| 015 | [Netlist editor with error display](015-netlist-editor/rd.md) | in-progress | medium | DennisPockrandt | dev | studio#004 (done) |
| 019 | [Test runner view: project tests, results, jump to the failing time](019-test-runner-view/rd.md) | blocked | medium | - | dev | studio#004, studio#008 |
| 020 | [Device and stimulus editor](020-stimulus-editor/rd.md) | blocked | hard | - | dev | MSpice#012 |
| 021 | [Report view: choose checks, export PDF, regenerate automatically](021-report-view/rd.md) | blocked | medium | - | dev | studio#004, MSpice#096 |
| 022 | [Live Monte Carlo and layout view](022-live-monte-carlo-view/rd.md) | blocked | medium | - | dev | studio#004, MSpice#112 |
| 025 | [Library panel ignores the mspice_path setting](025-library-mspice-path/rd.md) | ready | easy | - | dev | none |
| 026 | [Run panel keeps the old project's case after opening another project](026-run-on-project-change/rd.md) | ready | easy | - | dev | none |
| 027 | [GUI test part_editor_saves_with_backup failed once](027-flaky-part-save-test/rd.md) | ready | medium | - | dev | none |

## Releases

Open release: **0.1.0** ([plan](https://github.com/H-Held/MSpice/blob/dev/docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](https://github.com/H-Held/MSpice/blob/dev/docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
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

- 022: needs 004 and MSpice#112 (live stream) (Henry, 2026-12-11).
- 019: needs 004 and 008. 020: needs MSpice#012 (stimulus modes). 021: needs
  004 and MSpice#096 (PDF report) (all Henry, 2026-12-11).
- 005: needs 004 and MSpice#019 (progress JSON with patterns and cache).
  The MSpice ticket number is a placeholder, Henry replaces it.
- 006: needs 004 and MSpice#008 (`--threads`). MSpice#008 itself waits for
  MSpice#006 (sparse LU).
- 007: needs MSpice#020 and emu#003 (both ready) and 004.

MSpice#002 is done (2026-12-02). New feature tickets need no `Needs: MSpice#002`.
- 008: needs 004. 009: needs 004, 007 and MSpice#057. 010: needs 008 and 009.
- 011: needs 010 and MSpice#058.
- 012: needs MSpice#074 and 008. 014: needs MSpice#055 and 008.
- Release plan 0.1.0: MSpice `docs/RELEASE_0.1.0.md` (Henry, 2026-12-09).
- 008, 015: ready since 004 merged (2026-12-14). 013 now needs 008 and 015 (ESP32 screenshot with 011 in 0.2.0).

## Stale locks

None.

## Open decisions

None.

## Test changes

Entries stay after archiving.

- 007 will change `crates/studio-core/tests/about.rs` (expected engine line
  depends on probe state). Row in `docs/TEST_CHANGES.md` comes with that ticket.
- 023: TC-023-1 to TC-023-3, read-only save/write tests skip as root (probe
  first, `skipped: file writable (root?)`). Rows in `docs/TEST_CHANGES.md`.
