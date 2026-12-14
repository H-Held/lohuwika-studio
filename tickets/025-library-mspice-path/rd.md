# 025 - Library panel ignores the mspice_path setting

- Status: in-progress
- Difficulty: easy (two calls in the app, GUI tests with a fake checker)
- Task: none
- Requested by: Henry (found by cleanup studio#024)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/025-library-mspice-path
- Merge into: dev
- Needs: none
- Related: 004, 018, 024
- Decision: none
- Version impact: Z

## Goal

`mspice-libcheck` and the default library are found next to the `mspice`
program set in File > Settings, as studio#018 promised. Today only
`MSPICE_BIN` and `PATH` are used: `LibraryPanel::set_mspice_path` is never
called (open point of 018, lost in the merge of 004), and
`LibraryPanel::new` calls `find_installed_library(None, ..)`. The error
`STU181` tells the user to set `mspice_path` in File > Settings, which then
has no effect.

## Requirements

- R1: At start, the library panel's checker uses the saved `mspice_path`
  (program or folder) first, then `MSPICE_BIN`, then `PATH`.
- R2: After Save in File > Settings, the next opened part is checked with the
  new `mspice_path`.
- R3: The library folder field starts at the `library/` found next to the
  saved `mspice_path`, if any (same rules as `find_installed_library`).

## Edge cases and errors

- `mspice_path` empty or no `mspice-libcheck` next to it, none in
  `MSPICE_BIN`/`PATH`: `STU181` `mspice-libcheck not found; set mspice_path in File > Settings`, unchanged.
- Settings save fails (`STU014`): the checker stays as before.

## Affected areas

- `crates/studio-app/src/lib.rs`: pass the setting to `LibraryPanel` at
  start and after Save.
- `crates/studio-app/src/library.rs`: constructor with `mspice_path`.
- `crates/studio-app/tests/library.rs`: tests.

## Out of scope

- Engine lookup of `find_engine` (program only, studio#004 decision).
- Error texts and codes.

## Decisions and assumptions

- 2026-12-14: found in cleanup studio#024 (finding F14).
