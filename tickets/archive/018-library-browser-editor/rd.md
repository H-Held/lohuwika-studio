# 018 - Library browser and part editor with live validation

- Status: done
- Difficulty: hard (form generated from the part schema, live libcheck codes mapped to fields, curve preview)
- Task: S3
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/018-library-browser-editor
- Merge into: dev
- Needs: none (studio#002 done)
- Related: studio#015 (netlist editor, same error display pattern), LoHuWiKa `lohuwika-libcheck`
- Decision: none
- Version impact: Y

## Goal

The GUI is still thin (window, projects). Henry wants Studio to become
useful without the command line. First big piece: browse the part library
and edit parts with immediate feedback.

## Requirements

- R1: Library panel: tree by category from the LoHuWiKa `library/` folder of
  the configured LoHuWiKa installation (or a project library), search by id,
  `compatible` and description; shows part id, category, pins, licence.
- R2: Part editor: form generated from the part schema (libformat), one
  field per schema field with unit, help text and allowed range.
- R3: Live validation: after each change (debounce 300 ms) Studio runs
  `lohuwika-libcheck --json` on a temp copy and shows each error at its field
  with code and text; unknown field paths in a list below the form.
- R4: Curve preview for table fields (for example `l_vs_current`) as a plot; fewer than 2 points: text `Need at least 2 points`.
- R5: Save writes the TOML with the same formatting as the library (field
  order of the schema); a backup `<file>.bak` of the previous version.
- R6: Merge libraries: import parts from another folder; id conflicts listed,
  user chooses keep, replace or rename.

## Edge cases and errors

- Library folder missing: `STU180` `library folder not found: <path>` in the status bar, panel empty.
- libcheck not found: `STU181` `lohuwika-libcheck not found; set lohuwika_path in File > Settings`.
- Save fails: `STU182` `cannot save '<file>': <os reason>`, editor keeps the changes.

## Affected areas

- `crates/studio-app` (panels), `crates/studio-core` (library model, libcheck runner), tests, docs, `CHANGELOG.md`.

## Out of scope

- Part simulation preview (later). Online library.

## Decisions and assumptions

- 2026-12-11: Henry: GUI is not far yet; S3 first because it works without engine runs (assumed order).
- 2026-12-11: STU180 to STU189 reserved (assumed).
