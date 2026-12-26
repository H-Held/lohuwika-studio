# Progress 049

- 2026-12-26: Decision: a form with an empty field before a filled one is
  kept as a draft in the panel and not written; a note names the field.
  `StimulusForm::gap()` in studio-core. Tests, docs, CHANGELOG.
- 2026-12-26: Same root cause (found by 050, asked by the coordinator):
  panel fields are drawn from the document each frame, so a space typed at
  the end of the sweep "values" line was gone. `field()` keeps the typed
  text while it has focus (egui temp data). Test
  `typed_separator_stays_while_field_has_focus`.
- Next: full run, CI, merge.
