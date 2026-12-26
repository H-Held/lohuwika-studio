# 039 - Progress

Updated: 2026-12-26 04:40 UTC

## State

Branch created. Plan: tests only, no product code.

- R1, R2: new module `crates/studio-app/tests/gui/panes.rs`. Panes and the
  `NO_SIGNAL` text are only painted, so the tests read the shapes of the last
  frame (`Harness::output().shapes`): one filled rectangle per pane over the
  data area.
- R3, R4: `crates/studio-app/tests/tests_panel.rs` (hover, row colours from
  the text shapes) and `checks.rs` (`verdict_color(Unchecked)`).
- R5, R6: `crates/studio-core/tests/case_doc.rs`.

## Next step

Write the tests.

## Decisions and assumptions

- 2026-12-26: new file `tests/gui/panes.rs`, not `tests/gui/waveform.rs`.
  Reason: ticket 040 works on the redraw tests in that file.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
