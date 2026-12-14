# 002 - Project workspace: create, open, manage

- Status: done
- Difficulty: medium (new state model, file format, first real screens; no engine link)
- Task: S1 (part, S1 stays open)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/002-project-workspace
- Merge into: dev
- Needs: none
- Related: studio#003, studio#004 (use the project folder)
- Decision: none
- Version impact: Y

## Goal

Own projects with a fixed folder structure, made by one click. Counter-design to
LTspice: no loose files, no "where did my result go". Start screen has "New
project", "Open project" and a recent-projects list. Logic lives in
`studio-core`, testable without a window.

## Requirements

- R1: `studio-core`: `Project::create(parent_dir, name)` makes
  `<parent_dir>/<name>/` with the folders `netlists/`, `libraries/`, `kicad/`,
  `cases/`, `results/` and the file `studio-project.toml`. File keys:
  `studio_project_format = "1.0"`, `name`, `created` (UTC date). Nothing else.
- R2: `Project::open(dir)` reads `studio-project.toml`, checks the format with
  the existing MAJOR check, and lists the five folders. A missing folder is
  made again, no file is changed or removed.
- R3: Project name rules: 1 to 64 characters, letters, digits, `-`, `_`, space;
  no leading or trailing space; not a Windows reserved name (`CON`, `NUL`,
  `COM1`...). Otherwise `STU010`.
- R4: `create` into an existing non-empty folder or an existing project: `STU011`,
  nothing written. `open` on a folder without `studio-project.toml`: `STU012`.
  Unknown MAJOR format: `STU013` (uses `STU002` data, own text for users).
- R5: Recent projects: list of up to 10 paths, newest first, stored in the OS
  per-user config folder (`studio-recent.toml`). A path that no longer exists is
  shown greyed with "not found" and can be removed. It is never auto-deleted from
  disk.
- R6: `studio-app` start screen: buttons "New project", "Open project",
  recent list. Native folder dialog via a permissive crate (`rfd`, MIT) or egui
  only. After create or open the main view shows project name and the five
  folders as a tree. Menu "File": "New project", "Open project", "Close
  project". A project is never required to view "About".
- R7: Folder dialog logic is behind a trait so tests give a path without a
  dialog.

## Edge cases and errors

- Exact texts (GUI and `Display`):
  - `STU010`: `invalid project name '<name>': use 1 to 64 letters, digits, '-', '_' or space`
  - `STU011`: `cannot create project: '<path>' is not empty`
  - `STU012`: `'<path>' is not an LoHuWiKa Studio project (studio-project.toml missing)`
  - `STU013`: `project format <version> is not supported, supported formats are 1.x`
- `studio-project.toml` that is not valid TOML or has no `name`: `STU012` with
  reason appended after ` : `.
- Read-only parent folder: `STU014` `cannot write '<path>': <os reason>`, no
  half-made folder is left (remove only what this call made).
- Recent file broken or unwritable: ignored, app starts, no crash.

## Affected areas

- `crates/studio-core/`: `project.rs`, `recent.rs`, `error.rs`, tests.
- `crates/studio-app/`: start screen, project tree, menu.
- `Cargo.lock`, `deny.toml` (only if a licence exception is unavoidable: then
  stop and open a decision), `THIRD_PARTY.md`, `CHANGELOG.md`.

## Out of scope

- Import of files (studio#003), running (studio#004), project settings such as
  cores (studio#006).
- Sidecar `<project>.lohuwika.toml` of the engine: Studio does not write it here.

## Decisions and assumptions

- 2026-12-03: Studio keeps its own `studio-project.toml`; the engine sidecar
  format belongs to LoHuWiKa and is not duplicated (assumed).
- 2026-12-03: error codes `STU010` to `STU019` are reserved for this ticket
  (assumed). Later tickets use `STU02x` (003), `STU03x` (004), `STU04x` (005),
  `STU05x` (006), `STU06x` (007).
