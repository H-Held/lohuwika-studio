# 014 - Show measurement and check results (PASS/FAIL)

- Status: in-progress
- Difficulty: medium (reads JSON report, table, link to cursor)
- Task: INT-09 (Studio side)
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/014-check-results
- Merge into: dev
- Needs: MSpice#055 (`--report json` on MSpice `dev`); studio#008 (waveform view on `dev`)
- Related: MSpice#054, MSpice#070
- Decision: none
- Version impact: Y

## Goal

The same PASS/FAIL that CI shows, inside Studio, next to the curves.

## Requirements

- R1: Runner adds `--report json <result>.json`; after the run a "Checks"
  pane lists measurements with value, unit, limits, PASS/FAIL in colour.
- R2: Run summary in status bar: `<passed>/<total> checks passed`.
- R3: Click on a measurement with a time (e.g. `find at`, trig/targ) moves
  the cursor there.
- R4: Exit code 3 (failed checks) is state `Finished` with failed checks,
  not `Failed` (studio#004 R5 changed for code 3 only).

## Edge cases and errors

- Report missing or unreadable: `STU120: check report <file> cannot be read: <reason>`, curves still shown.
- Report version MAJOR not 1: `STU121: check report version <v> not supported`.

## Affected areas

- `crates/studio-core/` (report reader, runner arguments), `crates/studio-app/` (pane), tests, `CHANGELOG.md`.

## Out of scope

- Editing `.meas` in Studio.

## Decisions and assumptions

- 2026-12-09: Error codes STU120–STU129 (assumed).
