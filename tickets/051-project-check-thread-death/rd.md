# 051 - Stimulus editor: a dead check thread never shows STU202 and leaves the check copy

- Status: in-progress
- Difficulty: easy (error is never shown; a temporary file stays in the project: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/051-project-check-thread-death
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: patch (bug fix)

## Goal

`ProjectCheck::poll` (`crates/studio-core/src/stimuli/check.rs`) stores the
result of a dead check thread (`Disconnected`, for example a panic in the
checker) with `text: String::new()`. `StimulusEditor::current_check` compares
it with the current text, so `STU202` "check stopped unexpectedly" is never
shown and Save says "checking" until the next edit. `check_copy` removes the
`.studio-check-*` copy only on a normal return, so after a panic it stays in
the project folder. Found by cleanup studio#047.

## Requirements

- R1: A check thread that ends without a result gives `STU202` with `check stopped unexpectedly` for the text it checked, shown at once.
- R2: The check copy is removed also when the checker panics (drop guard).
- R3: A normal check: behaviour unchanged.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-core/src/stimuli/check.rs`, maybe `crates/studio-core/src/stimuli/mod.rs`, `crates/studio-core/tests/stimuli.rs`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
