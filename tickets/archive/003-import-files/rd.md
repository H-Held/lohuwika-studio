# 003 - Import buttons: KiCad files, libraries, ready simulation cases

- Status: done
- Difficulty: hard (own KiCad S-expression reader, licence boundary, safe copy rules)
- Task: S1 (part, S1 stays open)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/003-import-files
- Merge into: dev
- Needs: studio#002 (project model on `dev`)
- Related: studio#004 (runs imported cases)
- Decision: none
- Version impact: Y

## Goal

Three clear buttons in the project view: "Import KiCad files", "Import
library", "Import simulation case". One click, one file dialog (several files
allowed), files land in the right project folder, user sees what happened.
No loose files, no manual copy. Counter-design to LTspice.

## Requirements

- R1: `studio-core`: `classify(path)` by extension, case-insensitive:
  `.kicad_sch`, `.kicad_pcb`, `.kicad_pro` -> KiCad (folder `kicad/`);
  `library.toml` and a folder that contains one, or `.lib`, `.sub`, `.mod`,
  `.cir` marked as library by the user button -> libraries (folder
  `libraries/`); `.cir`, `.sp`, `.net`, `.spice` and `*.lohuwika.toml` via the
  case button -> simulation case (folder `cases/`). The button decides the
  target, the extension decides if the file is accepted for it.
- R2: Import copies into the project folder; **the source file is never moved,
  changed or deleted.** Copy is byte-identical. Name clash: the existing file
  stays; the new one gets ` (2)`, ` (3)` before the extension; the user sees
  the final name.
- R3: KiCad files are checked with an **own** minimal S-expression reader
  (balanced brackets, first token). `.kicad_sch` must start with
  `(kicad_sch`, `.kicad_pcb` with `(kicad_pcb`, `.kicad_pro` is JSON and must
  parse as an object. Reader gives only: file kind, `version` number if
  present, sheet or title text if present. No netlist, no symbol logic (that
  belongs to LoHuWiKa and `lohuwika-eda`).
- R4: **Licence:** no KiCad code, no GPL, LGPL or AGPL crate, no copy of KiCad
  test files or grammar text. Only own code and crates under the permitted
  licences (AGENTS.md). Test inputs are written by hand for this ticket.
  Studio never links KiCad. Stated in the code comment of the reader and in
  `THIRD_PARTY.md`.
- R5: Result list after import in the GUI: per file "imported", "renamed to
  <name>" or "rejected: <reason>". One bad file does not stop the others.
- R6: Imported KiCad files are shown in the project tree. Running a KiCad
  schematic directly is **not** done here: the entry shows "KiCad files are
  stored only. Running needs a netlist case." (text, GUI).
- R7: Files above 256 MiB are rejected before copy. Symlinks are copied as
  files (content), not as links.
- R8: Import logic behind a trait for file choice, so tests need no dialog.

## Edge cases and errors

- `STU020`: `cannot import '<file>': unsupported file type '<ext>' for <button>`
- `STU021`: `cannot import '<file>': not a valid <kind> file (<reason>)`, for
  example `expected '(kicad_sch' at start`.
- `STU022`: `cannot import '<file>': file is larger than 256 MiB`
- `STU023`: `cannot import '<file>': cannot read: <os reason>`
- Empty file: `STU021` with reason `file is empty`.
- Binary content in `.kicad_sch`: `STU021` with reason `not text`.
- Unbalanced brackets: `STU021` with reason `unbalanced brackets at line <n>`.
- No project open: buttons disabled, tooltip "Open or create a project first".
- Target folder not writable: `STU014` (from studio#002), source untouched.

## Affected areas

- `crates/studio-core/`: `import.rs`, `kicad_sexpr.rs`, `error.rs`, tests.
- `crates/studio-app/`: three buttons, result list, tree entries.
- `THIRD_PARTY.md`, `CHANGELOG.md`, `README.md` (supported file types).

## Out of scope

- Netlist export from KiCad, Sim.* field reading, ERC: LoHuWiKa or `lohuwika-eda`.
- Drag and drop (later ticket).
- Parsing SPICE syntax. LoHuWiKa does that when running.

## Decisions and assumptions

- 2026-12-03: library button accepts LoHuWiKa `library.toml` folders and common
  SPICE model files (assumed). Engine-side library format check is called
  later through LoHuWiKa, not duplicated.
- 2026-12-03: size limit 256 MiB (assumed).
