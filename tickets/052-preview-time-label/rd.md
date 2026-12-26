# 052 - Stimulus preview: time label always starts at 0

- Status: in-progress
- Difficulty: easy (the label does not match the drawn axis: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/052-preview-time-label
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: patch (bug fix)

## Goal

`plot` (`crates/studio-app/src/stimuli_panel.rs`) draws from `t0` but the
label says `0 .. <t1> s`. Found by cleanup studio#047.

- `steps 1:5 2:6` on a drive without `default`: drawn from 1 s, labelled
  `0 .. 2.5 s`. A pwl file that starts after 0 does the same.

## Requirements

- R1: The label names the drawn time range `<t0> .. <t1> s`.
- R2: Previews that start at 0: label text unchanged.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-app/src/stimuli_panel.rs`, `crates/studio-app/tests/stimuli.rs`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
