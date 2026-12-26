# 039 - Progress

Updated: 2026-12-26 05:00 UTC

## State

Tests written and green (9d41711). No product code changed. No new test found a bug.

- R1, R2: new module `crates/studio-app/tests/gui/panes.rs`. Panes and the
  `NO_SIGNAL` text are only painted, so the tests read the shapes of the last
  frame (`Harness::output().shapes`): one filled rectangle per pane over the
  data area.
- R3, R4: `crates/studio-app/tests/tests_panel.rs` (hover, row colours from
  the text shapes) and `checks.rs` (`verdict_color(Unchecked)`).
- R5, R6: `crates/studio-core/tests/case_doc.rs`.

## Next step

Full run, then merge.

## Decisions and assumptions

- 2026-12-26: new file `tests/gui/panes.rs`, not `tests/gui/waveform.rs`.
  Reason: ticket 040 works on the redraw tests in that file.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test case_doc` | `test result: ok. 24 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-studio --test gui panes` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 71 filtered out` |
| `cargo test --release --locked -p lohuwika-studio --test tests_panel` | `test result: ok. 16 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-studio --test checks` | `test result: ok. 22 passed; 0 failed` |
| Mutation check, `tests_panel.rs` source changed by hand and restored: `Queued` weak, hover on every row | `test result: FAILED. 14 passed; 2 failed` (`failing_row_hover_text`, `queued_and_stopped_row_colors`) |

## Test changes

None.

## Open problems

None.
