# 050 - Stimulus editor: list sweep splits string values with spaces

- Status: in-progress
- Difficulty: easy (values change on the first edit: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/050-sweep-values-with-spaces
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: patch (bug fix)

## Goal

The panel shows `values` of a list sweep joined by `" "` and splits the
edited text with `split_whitespace` (`crates/studio-app/src/stimuli_panel.rs`,
`sweep`). docs/STIMULI.md names `"2 m"` as a valid string value. Found by
cleanup studio#047.

- `values = ["1 k", "2 k"]`, one character typed: `values = [1, "k", 2, "k"]`.

## Requirements

- R1: A list value with a space stays one value after an edit of another value (for example a `,` separator, decide and record).
- R2: Values without spaces give the same TOML as now.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-app/src/stimuli_panel.rs`, maybe `crates/studio-core/src/stimuli/doc.rs`, tests, `docs/STIMULI.md`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
