# 039 - Summary

## Result

New tests for all six items of cleanup finding F13. No product code
changed. No new test found a bug, so no new ticket and no `#[ignore]`.

- R1, R2: `crates/studio-app/tests/gui/panes.rs` (new module of `gui.rs`).
  Panes and `NO_SIGNAL` are only painted, so the tests read the shapes of the
  last frame (`Harness::output().shapes`): one rectangle in the pane colour
  as wide as the data area per pane, and the painted texts.
  `pane_per_signal_one_pane_each` (C1), `one_pane_for_all_signals` (C2),
  `no_signal_text_when_all_off` (C3, every mode; the text goes away with a
  signal on).
- R3, R4: `crates/studio-app/tests/tests_panel.rs`: `failing_row_hover_text`
  (C4; a passing row gives no hover text in twice the frames),
  `error_row_color`, `queued_and_stopped_row_colors` (C5; colour of the
  painted status text). `crates/studio-app/tests/checks.rs`:
  `unchecked_verdict_color_weak_039` (C5, light and dark).
- R5, R6: `crates/studio-core/tests/case_doc.rs`: `undo_keeps_undo_max_steps`,
  `undo_drops_oldest_after_undo_max` (C6), `line_of_offsets` (C7),
  `line_of_line_end_is_same_line`.

## Decisions

- 2026-12-26: new file `tests/gui/panes.rs`, not `tests/gui/waveform.rs`.
  Reason: ticket 040 works on the redraw tests in that file.
- 2026-12-26: shapes of the frame instead of a product accessor for panes.
  Reason: the ticket allows no product code; the shapes are what the user
  sees.

## Rejected approaches

- Pixel check of a rendered picture: slower, and the shapes say the same.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test case_doc` | `test result: ok. 24 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-studio --test gui panes` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 71 filtered out` |
| `cargo test --release --locked -p lohuwika-studio --test tests_panel` | `test result: ok. 16 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-studio --test checks` | `test result: ok. 22 passed; 0 failed` |
| Mutation check (`tests_panel.rs` source changed by hand, restored): `Queued` weak, hover on every row | `test result: FAILED. 14 passed; 2 failed` |
| `cargo test --workspace --release --locked --no-fail-fast` after merging `dev` | 41 `test result: ok` lines: 517 passed, 0 failed, 10 ignored |

fmt, clippy `-D warnings` and `cargo deny check` pass. All new tests are fast.

## Test changes

None (new tests only).

## Open points

None.

## Version impact

None (tests only).

Last complete PROGRESS.md: d673a8e.
