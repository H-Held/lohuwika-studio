# 053 - Stimulus editor: "Add stimulus" replaces an existing stimulus without asking

- Status: done
- Difficulty: easy (a stimulus the user wrote is lost: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: none
- Base: dev
- Branch: ticket/053-add-stimulus-replaces
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: patch (bug fix)

## Goal

"Add stimulus" (`crates/studio-app/src/stimuli_panel.rs`) calls
`set_stimulus(index, name, "constant 0")` also when the device already has a
stimulus for `name`. The old stimulus is replaced. Found by cleanup
studio#047.

## Requirements

- R1: "Add stimulus" is disabled (or refused with a message) when the drive already has a stimulus.
- R2: A drive without a stimulus: added as now.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-app/src/stimuli_panel.rs`, `crates/studio-app/tests/stimuli.rs`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
- 2026-12-26: R1 by a disabled button with a note naming the drive.
