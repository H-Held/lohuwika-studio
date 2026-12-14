# 026 - Run panel keeps the old project's case after opening another project

- Status: in-progress
- Difficulty: easy (state reset in the app, GUI tests with the fake runner)
- Task: none
- Requested by: Henry (found by cleanup studio#024)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/026-run-on-project-change
- Merge into: dev
- Needs: none
- Related: 004, 024
- Decision: none
- Version impact: Z

## Goal

A run belongs to its project. Today only "Close project" stops the run and
clears the selected case. With a project open, File > Open project or File >
New project switches to another project, but the selected case of the old
project stays: "Run" is enabled and runs the old project's case, writing its
result into the new project's `results/`. A running run goes on, and its
state line shows in the new project.

## Requirements

- R1: When another project becomes the open project (open or create), the
  running run is stopped and the selected case is cleared, as for "Close
  project".
- R2: After the switch, "Run" is disabled until a case of the new project is
  selected.

## Edge cases and errors

- Open fails (`STU012`, `STU013`): the current project stays, its case and
  run stay unchanged.
- Folder dialog cancelled, name dialog cancelled: nothing changes.

## Affected areas

- `crates/studio-app/src/lib.rs`: reset on project change.
- `crates/studio-app/tests/gui.rs`: tests.

## Out of scope

- Runner, result naming, error texts.

## Decisions and assumptions

- 2026-12-14: found in cleanup studio#024 (finding F15).
