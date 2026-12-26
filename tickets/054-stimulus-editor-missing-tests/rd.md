# 054 - Stimulus editor: missing tests found by cleanup 047

- Status: in-progress
- Difficulty: easy (tests only, no product code)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/054-stimulus-editor-missing-tests
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: none (tests only)

## Goal

Cleanup studio#047 found requirement paths of studio#020 without a test.
No bug is known there. A new test that fails is a bug: new ticket, not a
fix here.

## Requirements

- R1: `STU206` for `sweep` in another form (only `devices` is tested).
- R2: `STU201` (unreadable project file), `STU204` for an IO error at save, `STU030` from `CliProjectChecker` with a missing program.
- R3: Reload after `STU205` (docs/STIMULI.md, "File"); `project_libraries` (`libraries/` and `library.toml`).
- R4: Steps preview with the default taken from the part's `[[drives]]` (`part_drives`, `preview_context`).
- R5: "Add stimulus" pre-filled with the first free drive.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-core/tests/stimuli.rs`, `crates/studio-app/tests/stimuli.rs`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
