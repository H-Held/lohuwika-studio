# 061 - Stimulus editor: the typed drive name stays with the device index after removal, reload or project change

- Status: in-progress
- Difficulty: easy (state of the panel is not reset: bug, as studio#057)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#060)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/061-new-drive-other-device
- Merge into: dev
- Needs: none
- Related: 053, 054, 057, 060
- Decision: none
- Version impact: Z (bug fix)

## Goal

`StimuliPanel::new_drive` (`crates/studio-app/src/stimuli_panel.rs`) holds
the drive name of the "Add stimulus" field per device index. It is only
resized to the device count. It is never reset on `load` (other project),
"Reload" or the removal of a device. Found in cleanup studio#060 and
confirmed with a scratch test (not committed):

- Devices `a` and `b`. The user types `foo` into the "drive" field of `a`,
  then removes `a`. Device `b` is now index 0 and shows `foo` (expected:
  empty). Result of the scratch test: `left: ["foo"]`, `right: [""]`.
- With a part library the field is pre-filled with the first free drive of
  the part (studio#054 R5). After the removal of a device, every later
  device shows the pre-filled drive of the device before it, which may not
  be a drive of its own part. "Add stimulus" then adds a stimulus for that
  wrong drive name.
- The same after "Reload" or with another project: the old names stay.

## Requirements

- R1: The drive name field belongs to one device of one opened document.
  Removal of the device, "Reload" and opening another project drop its text;
  the field is then pre-filled again for its own part (studio#054 R5).
- R2: The typed name of a device stays while the user edits other fields,
  and moves with its device when an earlier device is removed.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-app/src/stimuli_panel.rs`, `crates/studio-app/tests/stimuli.rs`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 060.
- Error codes, messages and GUI texts that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#060 ([report](../../docs/reviews/2026-12-26-060-cleanup.md)).
- 2026-12-26: suggested fix: the same rule as the drafts of studio#057
  (`device_removed`, cleared in `load` and on "Reload").
