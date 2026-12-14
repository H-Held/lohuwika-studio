# 015 - Summary

- Result: done. Editor pane (right) for the selected case: line numbers,
  SPICE colours, undo/redo, find, save, `*` while unsaved, Run saves first,
  "New case" template; LoHuWiKa messages mark lines, click jumps; "Check"
  only if LoHuWiKa offers it (LoHuWiKa `dev` does not: hidden). Errors `STU130`
  to `STU132`. Docs: [docs/EDITOR.md](../../docs/EDITOR.md).
- Core: `case_doc.rs` (`CaseDoc`, `new_case`, `CASE_TEMPLATE`, `find`,
  `line_range`), `engine_messages.rs` (`line_number`, `line_messages`),
  `case_check.rs` (`CaseChecker`, `CliCaseChecker`, `CaseCheck`,
  `offers_check`); `Runner::stderr` (default method) and `RunControl::stderr`.
  fake-engine: `--help`, `check`.
- App: `editor.rs` (`CaseEditor`, colours `tokens`/`layout_job`); `lib.rs`
  only hooks (field, 2 calls in `show`, case click, Run, New case, close,
  settings). `App::with_case_checker`, `App::editor`.
- New dependencies: none.
- Version impact: Y
- Last complete progress: commit `3f119ab`, `tickets/015-netlist-editor/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Read `<netlist>:<n>:` and `line <n>`; location of another file (include) gives no line | real `lohuwika run` writes import errors as `<path>:<n>: error ...`; `line <n>` alone misses them. Still no SPICE parsing (C6) |
| 2026-12-14 | Failed run: every stderr line listed; finished run: only lines with a line number | warnings with line show; measurement table not listed |
| 2026-12-14 | Check offered = `lohuwika --help` has a line `lohuwika check ...`; asked on a thread | LoHuWiKa `dev` has no `check` (`lohuwika: error: unknown command 'check'`); no version table needed |
| 2026-12-14 | Own undo stack in `CaseDoc`, one step per change; shortcuts consumed before the text field | testable without window; egui undo groups by time |
| 2026-12-14 | Leaving a modified case saves it (other case, close project, other project, window close); save error keeps it open | no silent loss; no extra dialog |
| 2026-12-14 | Run with failed save does not start | run of an old file would show wrong results |
| 2026-12-14 | Full stderr via new default method `Runner::stderr`, `RunEvent`/`Error::RunFailed` unchanged | no break of other runners or of the 008 branch |
| 2026-12-14 | `STU130`, `STU131` texts as in rd.md (path without quotes); new `STU132` cannot read case | rd.md range STU130-139 |
| 2026-12-14 | Merge with 008: editor panel drawn after the waveform bottom panel | drawn before, it took the full right height and 3 waveform pointer tests failed (zoom box, wheel/pan, click cursor); after, all pass. No test changed |
| 2026-12-14 | Button names "Save case", "Keep my version", heading "Editor: <case>" | "Save" and "<case>" labels already used (settings, case list) |

## Rejected approaches

- egui built-in undo: time-grouped, not reachable for tests.
- Gutter as one label: line 7 not testable; per-line labels instead.

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: `editor_shows_line_numbers_and_colours`, `colours_of_comment_directive_element_value` (negative: `colours_not_from_values_in_first_word`) |
| C2 | pass: `type_undo_redo` (buttons and Ctrl+Z/Ctrl+Y); core `undo_redo_returns_to_each_state` |
| C3 | pass: `run_saves_first` (case text on disk at start = edited text, `*` gone), `save_button_writes_file`, `switching_case_saves_the_old_one` |
| C4 | pass: `edit_without_save_shows_star_and_keeps_file` |
| C5 | pass: `run_error_marks_line_and_jumps` (tooltip at line 7, link -> `Line 7`); with the real process and fake-engine: core `runner_keeps_whole_stderr_of_failed_run` |
| C6 | pass: `grep -rnE "directive|starts_with\('\.'\)|\.tran" crates/studio-core/src` only `CASE_TEMPLATE` text and the hidden-file check of `cases()`; line numbers only in `engine_messages.rs` |
| C7 | pass: `check_hidden_without_check_command`; core `cli_check_probe_and_run_with_fake_engine`, `check_offered_only_with_usage_line`; real LoHuWiKa `dev` help: no check line. Positive: `check_shown_and_marks_lines_when_offered` |
| C8 | pass: `new_case_has_template`, core `new_case_has_tran_and_one_comment`; negative `new_case_error_shows_exact_text`. Template runs with real `lohuwika run` (exit 0, CSV) |
| C9 | pass: `changed_on_disk_reload`, `changed_on_disk_keep_my_version` (exact `STU130` text, both buttons) |
| C10 | pass: `save_error_keeps_text` (read-only file; as root a folder in its place), core `save_error_keeps_text` |
| C11 | pass: `error_beyond_end_listed_without_jump` |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (Linux, Rust 1.97.0) | 204 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100, Docker `rust:1.100`) | clean, exit 0 |
| `cargo fmt --all --check` | clean |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |
| After merge with `origin/dev` (studio#008), merge `ba52a74`: `cargo test --workspace --release --locked` (Rust 1.97.0) | 252 passed, 0 failed, 2 ignored (008 GUI tests in `gui` 41 passed, editor 19 passed) |
| After merge: `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`) | clean, exit 0 |
| After merge: `cargo fmt --all --check`; `cargo deny --locked check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| After CI fix (fake probe 300 ms, bounded waits): `cargo test --workspace --release --locked` | 252 passed, 0 failed, 2 ignored; `editor` 20 of 20 runs passed |
| After CI fix: clippy (Docker `rust:1.100`), fmt, deny | clean, exit 0; clean; `advisories ok, bans ok, licenses ok, sources ok` |

New tests: 20 in `crates/studio-core/tests/case_doc.rs`, 19 in
`crates/studio-app/tests/editor.rs`, all fast (< 0.1 s per file). Mutation
check: `save_for_run` without save -> 3 tests fail.

## Test changes

None on tests of `dev`. Own new test fixed before merge (CI run
49274666083, ubuntu and windows): `check_shown_and_marks_lines_when_offered`
clicked "Check" before the thread that asks `--help` had answered; one
`harness.run()` stops at a delayed repaint. Now the fake answers after
300 ms (reproduces the CI panic without the wait), both check tests wait
for the answer (`CaseEditor::check_asking`, bounded 10 s loop), and the
positive test also asserts the button is hidden while asking. Nothing
loosened; the negative test now checks "hidden" after the answer, not
only before.

## Open points

- Screenshot for Henry (no GPU snapshot in tests): editor pane with colours,
  line numbers aligned with text rows, line 7 red after a failed run with
  `(line 7)`, tooltip on the number, `*` in the window title.
- `lohuwika check`: does not exist in LoHuWiKa. If wanted, LoHuWiKa ticket; Studio
  shows the button when `--help` lists `lohuwika check <netlist>`.
- Merge with 008: both touch `App` fields, `show()` and `run_view`; editor
  edits in `lib.rs` are small hooks.
- Archive move, board, lock: by the caller at merge.
