# 015 - Progress

Updated: 2026-12-14 UTC

## State

- Core done (not yet tested): `case_doc.rs` (CaseDoc: undo/redo, save STU131,
  disk change STU130, reload/keep, find, `new_case` + template),
  `engine_messages.rs` (line numbers from MSpice stderr), `case_check.rs`
  (R4 check probe via `mspice --help`), `Runner::stderr` + `RunControl::stderr`.
- Errors STU130 changed on disk, STU131 cannot save, STU132 cannot read.
- fake-engine: `--help` (lists `mspice check` only with env `FAKE_ENGINE_CHECK`), `check <case>`.

## Next step

- App module `crates/studio-app/src/editor.rs`, small hooks in `lib.rs`.
- Tests: core `tests/case_doc.rs`, app `tests/editor.rs` (kittest).

## Decisions and assumptions

- 2026-12-14: real MSpice writes `<netlist>:<n>: error ...` (import
  diagnostics) and `... (line <n>)` (E1002). Both read; other file prefix
  (include) gives no line. Reason: `line <n>` alone misses most real errors.
- 2026-12-14: MSpice `dev` has no `check` command (`mspice: error: unknown
  command 'check'`). Button shown only if `mspice --help` lists a line
  `mspice check ...`. Asked on a thread, GUI never waits.
- 2026-12-14: own undo stack in core (not egui's), shortcuts consumed before
  the text field; testable without a window.
- 2026-12-14: leaving a modified case (other case, close project, close
  window) saves it first; save error keeps the case open.
- 2026-12-14: full stderr through new `Runner::stderr` default method: no
  change to `RunEvent`/`Error::RunFailed` (008 branch matches on them).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
