# 025 - Library panel ignores the lohuwika_path setting

- Status: done
- Difficulty: easy (two calls in the app, GUI tests with a fake checker)
- Task: none
- Requested by: Henry (found by cleanup studio#024)
- Locked by: none
- Base: dev
- Branch: ticket/025-library-lohuwika-path
- Merge into: dev
- Needs: none
- Related: 004, 018, 024
- Decision: none
- Version impact: Z

## Goal

`lohuwika-libcheck` and the default library are found next to the `lohuwika`
program set in File > Settings, as studio#018 promised. Today only
`LOHUWIKA_BIN` and `PATH` are used: `LibraryPanel::set_lohuwika_path` is never
called (open point of 018, lost in the merge of 004), and
`LibraryPanel::new` calls `find_installed_library(None, ..)`. The error
`STU181` tells the user to set `lohuwika_path` in File > Settings, which then
has no effect.

## Requirements

- R1: At start, the library panel's checker uses the saved `lohuwika_path`
  (program or folder) first, then `LOHUWIKA_BIN`, then `PATH`.
- R2: After Save in File > Settings, the next opened part is checked with the
  new `lohuwika_path`.
- R3: The library folder field starts at the `library/` found next to the
  saved `lohuwika_path`, if any (same rules as `find_installed_library`).

## Edge cases and errors

- `lohuwika_path` empty or no `lohuwika-libcheck` next to it, none in
  `LOHUWIKA_BIN`/`PATH`: `STU181` `lohuwika-libcheck not found; set lohuwika_path in File > Settings`, unchanged.
- Settings save fails (`STU014`): the checker stays as before.

## Affected areas

- `crates/studio-app/src/lib.rs`: pass the setting to `LibraryPanel` at
  start and after Save.
- `crates/studio-app/src/library.rs`: constructor with `lohuwika_path`.
- `crates/studio-app/tests/library.rs`: tests.

## Out of scope

- Engine lookup of `find_engine` (program only, studio#004 decision).
- Error texts and codes.

## Decisions and assumptions

- 2026-12-14: found in cleanup studio#024 (finding F14).
