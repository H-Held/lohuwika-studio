# Ticket board

Last updated: 2026-12-26. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 009 | [Start lohuwika-emu with a run, firmware co-simulation from Studio](009-emu-process/rd.md) | in-progress | hard | dennisclaude1 | dev | none (studio#004, studio#007, LoHuWiKa#057 done) |
| 010 | [Pin and UART view for firmware runs](010-pin-uart-view/rd.md) | blocked | medium | - | dev | studio#008 (done); studio#009 (events file per run) |
| 011 | [ESP32 example in Studio and product acceptance test](011-esp32-example-acceptance/rd.md) | blocked | medium | - | dev | studio#010 (pin and UART view on `dev`); LoHuWiKa#058 (example files on LoHuWiKa `dev`) |
| 012 | [Live edit: change part values while the simulation runs](012-live-edit/rd.md) | blocked | hard | - | dev | LoHuWiKa#074 (`lohuwika session` on LoHuWiKa `dev`); studio#008 (done) |
| 041 | [Live layout view: `lohuwika live` in the Live panel](041-live-layout-view/rd.md) | blocked | medium | - | dev | LoHuWiKa#113 (`lohuwika live` on LoHuWiKa `dev`); studio#022 (done) |
| 060 | [Cleanup after 056, 057, 054, 058, 059](060-cleanup/rd.md) | in-progress | medium | dennisclaude1 | dev | none |
| 061 | [Stimulus editor: the typed drive name stays with the device index after removal, reload or project change](061-new-drive-other-device/rd.md) | ready | easy | - | dev | none |

## Releases

Open release: **0.1.0** ([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
"Must" tickets (critical path first), then any `ready` ticket.

- 0.1.0 Must: **004 → 008**, 007, 013, 015, 016. Nice: 014, 003.
- 0.2.0 Must: **009 → 010 → 011**. Nice: 012, 014.
- Later: 012. Done: 006, 005 (2026-12-26).

## Can start now

- 061: found by cleanup 060 (2026-12-26), `Needs: none`.
- 056, 057: found by cleanup 055 (2026-12-26), `Needs: none`.
- 048 to 054: found by cleanup 047 (2026-12-26), `Needs: none`. 048 loses project file data: first.
- 036 to 039: found by cleanup 034 (2026-12-26), `Needs: none`. 040 done (2026-12-26): full run `scripts/full-test.sh`.
- 009: locked 2026-12-26 by dennisclaude1. Must for 0.2.0.
- 025 to 027: found by cleanup 024 (2026-12-14), `Needs: none`.
- 023: test bug found by the ultrasonic board simulation (Lucas, 2026-12-11), `Needs: none`.
- 018: Henry's request of 2026-12-11 (library browser and editor).
- 003, 004: studio#002 merged on 2026-12-07.

- Next cleanup: also the files skipped by cleanup 055 ([report](../docs/reviews/2026-12-26-055-cleanup.md#skipped-files)) (2026-12-26).

## Waiting (and why)


LoHuWiKa#002 is done (2026-12-02). New feature tickets need no `Needs: LoHuWiKa#002`.
- 011: needs 010 and LoHuWiKa#058.
- 041: needs LoHuWiKa#113 (`lohuwika live`, in progress there); 022 done. Split from 022 on 2026-12-26.
- 012: needs LoHuWiKa#074 and 008. 014: needs LoHuWiKa#055 and 008.
- Release plan 0.1.0: LoHuWiKa `docs/RELEASE_0.1.0.md` (Henry, 2026-12-09).

## Stale locks

None.

## Open decisions

- [2026-12-26-040-agents-full-run-command](../decisions/open/2026-12-26-040-agents-full-run-command.md): `AGENTS.md` names `scripts/full-test.sh` for all tests? Blocks nothing (studio#040).
- [2026-12-26-058-ci-wall-time-step](../decisions/open/2026-12-26-058-ci-wall-time-step.md): CI wall-time step also runs `progress_rate_wall_time` (`.github/` protected)? Blocks nothing (studio#058).

## Test changes

Entries stay after archiving.

- 058: TC-058-1, `progress_rate` measures CPU time of the GUI thread (50 ms
  unchanged); wall time kept as `speed_slow::progress_rate_wall_time`. Row in `docs/TEST_CHANGES.md`.
- 007: TC-007-1, `crates/studio-core/tests/about.rs` takes probe states; exact
  `LoHuWiKa engine: not connected` kept for `NotFound`. Row in `docs/TEST_CHANGES.md`.
- 023: TC-023-1 to TC-023-3, read-only save/write tests skip as root (probe
  first, `skipped: file writable (root?)`). Rows in `docs/TEST_CHANGES.md`.
- 028: TC-028-1, `waveform_cursor_delta_and_frequency` expects `1/Δt = 1.000 kHz` (SI format). Row in `docs/TEST_CHANGES.md`.
- 029: TC-029-1, redraw test measures CPU time of the drawing thread (limit 16 ms kept); wall time as `speed_slow::waveform_redraw_wall_time`. Row in `docs/TEST_CHANGES.md`.
- 043: TC-043-1 to TC-043-3, `run_after_finish`, `fake_runs_ok` and
  `new_engine_no_error` no longer expect `Running` from the first `poll` of a
  short fake; new `running_while_engine_runs`. Rows in `docs/TEST_CHANGES.md`.
- 033: TC-033-1, `needs_engine_report_1_1` accepts report 1.x from 1.1 on (LoHuWiKa `dev` writes 1.4). Row in `docs/TEST_CHANGES.md`.
- 035: TC-035-1, report tests build the expected PDF path with OS separators (`pdf_path`); line still exact. Row in `docs/TEST_CHANGES.md`.
- 045: TC-045-1, live GUI test builds the expected case path with OS separators; its fake engine tolerates a poisoned mutex, so a failure no longer aborts the binary. Row in `docs/TEST_CHANGES.md`.
