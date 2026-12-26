# 047 - Summary

- Result: done. 29 findings: 13 fixed, 7 as new tickets (048 to 054), 9
  kept with reason. Refactor only: same GUI texts, error codes and messages,
  public API; no test file changed.
- Scope: 035, 040, 044, 020, 043, and the files skipped by 042 (board note).
- Base commit: `2e0d9d8` (`dev` at lock time); `dev` merged in at `bb604d7`
  (045) and `ffed1bd` (046).
- Findings table (file, kind, result for every finding), changes, skipped
  files: [docs/reviews/2026-12-26-047-cleanup.md](../../../docs/reviews/2026-12-26-047-cleanup.md).
- Merged into: dev.
- Version impact: none. No CHANGELOG entry: impact none, and `CHANGELOG.md`
  was in locked areas (009, 046).
- Last complete progress: commit `adc5033`, `tickets/047-cleanup/PROGRESS.md`.

## Fixed

F1 to F3 `report.rs` (`open_command`, `set_list` and `write_report`,
parentheses in `after_run`), F4 `report::read_lines` is `spawn_line_reader`,
F6 `part.rs` uses `stimuli::value_text`, F8 to F10 `stimuli/doc.rs`
(`entry_mut`, `remove_entry`, `text_at`, private `line_col`), F12 profile
preview checks the empty name first, F14 to F16 `stimuli_panel.rs`
(`try_edit`, `errors_at`, one `value_range`).

## New tickets

- [048](../../048-tolerance-items-data-loss/rd.md): a tolerance edit deletes `[[tolerance.items]]` (F20, data loss; first).
- [049](../../049-stimulus-form-empty-field-shift/rd.md): a cleared middle field moves the later values left (F21).
- [050](../../050-sweep-values-with-spaces/rd.md): list sweep splits string values with spaces (F22).
- [051](../../051-project-check-thread-death/rd.md): dead check thread: no `STU202`, check copy stays (F23).
- [052](../../052-preview-time-label/rd.md): preview time label always starts at 0 (F24).
- [053](../../053-add-stimulus-replaces/rd.md): "Add stimulus" replaces an existing stimulus (F25).
- [054](../../054-stimulus-editor-missing-tests/rd.md): missing stimulus editor tests (F26).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | 009's `Affected areas` (whole crates) taken as the files its branch changes | as cleanups 034 and 042 |
| 2026-12-26 | Files of 009 and 046 skipped (list in the report); 045 files reviewed after its merge | R5; 045 merged at 09:04, 046 during the full-run wait |
| 2026-12-26 | Bugs F20 to F25 as one ticket each, missing tests as one ticket | R3; a fix changes behaviour |
| 2026-12-26 | No performance change, no benchmark | F18 needs `mod.rs` (046) and has no measured problem |

## Rejected approaches

- One generic engine for live and report (F5): needs a new generic public type.
- Showing both panel errors (F17): GUI change.

## Tests

| Command | Result (summary line) |
|---|---|
| `scripts/full-test.sh -j 4` (`ffed1bd`, Linux) | `full run: ok`; step 1: 41 binaries, 559 passed, 0 failed, 13 ignored; step 2: `speed_slow::waveform_redraw_wall_time ... ok`; step 3: 573 listed tests, none missing |
| `cargo test --release --locked -p studio-core --lib --test report --test stimuli --test library --test live` (before the 046 merge) | 17, 24, 28, 34, 18 passed; 0 failed |
| `cargo test --release --locked -p lohuwika-studio --lib --test stimuli --test report --test library` (before the 046 merge) | 5, 5, 8, 19 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| GitHub Actions `rust` on the branch (`a1a6087`, run 51931985817) | all 5 jobs green: Linux, macOS, Windows, real engine, dependencies |

## Test changes

None. No test merged or removed.

## Open points

- Kept findings to look at again: F5, F7, F11, F13, F17 to F19, F27 to F29,
  and 042 F9, F13 to F18.
- Next cleanup: the files skipped here (report, "Skipped files").
