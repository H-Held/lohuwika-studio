# Summary 049

## Result

Root cause: the panel draws every field from the document each frame, and
`StimulusForm::text()` joins fields by position. A cleared middle field
(ramp "to", random "mean") moved later values left; a space typed at the end
of the sweep "values" line (found by 050) was gone in the next frame.

- `StimulusForm::gap()` (studio-core): the first empty field with a filled
  field after it, among the fields written by position.
- Panel: a form with a gap is kept as a draft per device and drive and is
  not written. The note `Fill '<field>' to write the stimulus; the file keeps
  '<text>'` names the field. Filled again: written, draft gone. The draft is
  dropped when the file text of the stimulus changes.
- Panel text fields (`field()`): while a field has focus it shows the typed
  text (egui temp data); the document gets the value at once.
- `random`: empty positional fields are left out (no double spaces).

## Decisions

- 2026-12-26: R1 by "the form keeps the empty field until it is filled"
  (draft in the panel), not "refuse the edit". Reason: refusing would put
  the old value back in the field at once, so the user could not clear and
  retype it.
- 2026-12-26: the sweep "values" separator is covered here (coordinator,
  same root cause). Fix in the shared `field()` helper, so all single-line
  fields behave the same.

## Rejected approaches

- A placeholder word for an empty field: not part of the `.stim` format.

## Tests

- studio-core `tests/stimuli.rs`: `cleared_middle_field_is_a_gap` (R1),
  `cleared_last_field_is_no_gap` (R1 negative, R2).
- studio-app `tests/stimuli.rs`: `cleared_middle_field_keeps_other_values`
  (R1), `cleared_last_field_is_written` (negative),
  `typed_separator_stays_while_field_has_focus` (values line, with negative:
  without focus the field shows the document).
- Fails before: the GUI tests on origin/dev gave `test result: FAILED. 8
  passed; 2 failed` (file became `ramp 0 0 1`; field showed `1 2`).
- `scripts/full-test.sh`: `full run: ok`, 574 passed, 0 failed, 13 ignored.
- CI run 51937391901 on the ticket branch: all jobs green (ubuntu, windows, macos, real engine, licences).

## Test changes

None. Only new tests.

## Open points

- Stimulus form fields (ramp, sine, ...) use no focus draft: a space typed
  inside such a field is not kept. Words with spaces are no valid argument
  there.

## Version impact

Patch (Z).

## Last complete PROGRESS.md

e8783f4
