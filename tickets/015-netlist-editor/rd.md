# 015 - Netlist editor with error display

- Status: blocked
- Difficulty: medium (text editor widget, errors from MSpice, file handling)
- Task: S1 (part)
- Requested by: Henry
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/015-netlist-editor
- Merge into: dev
- Needs: studio#004 (runner on `dev`)
- Related: studio#003 (KiCad import later), MSpice#076
- Decision: none
- Version impact: Y

## Goal

Users write and change their own circuits in Studio, not only open
examples. Errors point to the line.

## Requirements

- R1: Editor pane for the case netlist: line numbers, SPICE syntax colours
  (comments, directives, element letters, values), undo/redo, find.
- R2: Save writes the file; Run saves first. Unsaved state shown in title (`*`).
- R3: Errors come only from MSpice (no own parser, product rule "no
  duplicate logic"): after Run, stderr lines with `line <n>` mark that line
  red with the message as tooltip; click on the error jumps there.
- R4: "Check" button runs MSpice without simulation if MSpice offers it
  (`mspice check` or equivalent); otherwise hidden.
- R5: New case: template with `.tran` and one comment line.

## Edge cases and errors

- File changed on disk while open: `STU130: <file> changed on disk. Reload or keep your version?` with both choices.
- Save fails: `STU131: cannot save <file>: <reason>`, text kept in editor.
- Error line number beyond file end: message shown in error list without jump.

## Affected areas

- `crates/studio-app/` (editor pane), `crates/studio-core/` (error line parse from stderr text), tests, `CHANGELOG.md`.

## Out of scope

- Schematic editor (KiCad is the editor). Auto-completion.

## Decisions and assumptions

- 2026-12-09: Only line numbers are read from MSpice messages (`line <n>`), no own syntax check (assumed). Error codes STU130–STU139.
