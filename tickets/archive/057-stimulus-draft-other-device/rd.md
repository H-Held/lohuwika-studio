# 057 - Stimulus editor: a draft form stays after device removal, reload or project change

- Status: done
- Difficulty: easy (state of the panel is not reset: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#055)
- Locked by: none
- Base: dev
- Branch: ticket/057-stimulus-draft-other-device
- Merge into: dev
- Needs: none
- Related: 049, 055
- Decision: none
- Version impact: patch (bug fix)

## Goal

`StimuliPanel::drafts` (`crates/studio-app/src/stimuli_panel.rs`,
studio#049) keeps a form with a gap per device index and drive, with the
file text it was made from. It is never cleared on `load` (other project),
"Reload" or the removal of a device. A draft is shown when index, drive and
text match. Found by reading the code in cleanup studio#055:

- Device 0 and device 1 have drive `vin` with `ramp 0 5 0 1`. The user
  clears "from" of device 0 (draft with a gap), then removes device 0. Old
  device 1 is now index 0 and shows the draft of the removed device.
- The same with another project whose device 0 has the same drive and text.

## Requirements

- R1: A draft belongs to one device of one opened document. Removal of the
  device, "Reload" and opening another project drop it.
- R2: A draft stays while the user edits other fields of the same project
  (studio#049 R1 as now).
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-app/src/stimuli_panel.rs`, `crates/studio-app/tests/stimuli.rs`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 055.
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#055 ([report](../../docs/reviews/2026-12-26-055-cleanup.md)).
- 2026-12-26: drafts keep the index key; dropped on load and Reload, moved or
  dropped on device removal.
