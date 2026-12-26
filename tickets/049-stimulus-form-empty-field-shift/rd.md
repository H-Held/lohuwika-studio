# 049 - Stimulus editor: clearing a middle field moves the later values left

- Status: ready
- Difficulty: medium (values the user typed go into the wrong field: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: none
- Base: dev
- Branch: ticket/049-stimulus-form-empty-field-shift
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: patch (bug fix)

## Goal

`StimulusForm::text()` (`crates/studio-core/src/stimuli/mode.rs`) joins the
fields by position. Generic modes drop empty fields; `random` leaves an empty
slot that `split_whitespace` drops when the text is read back. Found by
cleanup studio#047.

- `ramp 0 5 0 1`, field "to" cleared: the text is `ramp 0 0 1`, read back as
  from 0, to 0, start 1, end empty.
- `random 8 2 1 seed=7`, mean cleared: read back with mean 2.

## Requirements

- R1: Clearing a field never moves the value of another field. For example, the form keeps the empty field until it is filled, or the text is not written while a field before a filled one is empty (decide and record).
- R2: Forms without an empty field give the same text as now (existing tests pass).
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-core/src/stimuli/mode.rs`, maybe `crates/studio-app/src/stimuli_panel.rs`, tests, `docs/STIMULI.md`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
- 2026-12-26 (studio#050): the sweep "values" field has the same cause: a
  separator typed at the end is gone in the next frame. Cover it too if the
  fix keeps form state ([050 summary](../archive/050-sweep-values-with-spaces/SUMMARY.md)).
