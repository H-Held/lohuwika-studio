# 035 - Windows CI red: report tests expect a path with `/`

- Status: in-progress
- Difficulty: easy (two tests, path text on Windows)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/035-windows-report-path
- Merge into: dev
- Needs: none
- Related: studio#021, studio#032
- Decision: none
- Version impact: none

## Goal

`dev` is red on `Test (windows-2025)` since the merge of studio#021 (runs
51873489572 on 529aaa8, 51873851939 on studio#032). Linux and macOS are green.
Two tests in `crates/studio-core/tests/report.rs` fail:

- `export_writes_pdf_and_status_shows_path` (line 401): `left: Done { line:
  "report: wrote C:\\...\\results\\report.pdf (3 checks, 0 FAIL)" }`, `right:
  ... "C:\\...\\results/report.pdf ..."`. The test builds the expected text from
  `project.path().join("results/report.pdf")`; on Windows `display()` keeps the
  `/`.
- `watch_shows_new_regeneration_line` (line 79): timeout, same mixed path in
  the expected `last` line (line 511).

Found by studio#032 (2026-12-26). Not fixed there: other ticket, other files.

## Requirements

- R1: Both tests pass on Windows, Linux and macOS. First find out whether the
  test or the product is wrong (which path text does Studio show the user?).
- R2: If the test is wrong: test change with `TC-035-n`, all five places.

## Edge cases and errors

- Same mixed path at line 640 (`dir.path().join("results/report.pdf")`): check it.

## Affected areas

- `crates/studio-core/tests/report.rs`, maybe `crates/studio-core/src/report*`

## Out of scope

- Other Windows behaviour.

## Decisions and assumptions

- 2026-12-26: probably a test bug (expected path built with `/`) (assumed).
