# 034 - Progress

Updated: 2026-12-26 UTC

## State

Locked. Review done, `fixed` findings refactored (commits `995f523`, `bbe7c33`). Report `docs/reviews/2026-12-26-034-cleanup.md`. Base commit: `e219226` (`dev` at lock time).

## Next step

SUMMARY, archive, merge.

## Decisions and assumptions

- 2026-12-26: 007 and 021 were merged after 034 was created. They are not in
  scope; they count for the next cleanup.
- 2026-12-26: locked tickets 006, 009, 032. Their `Affected areas` and the
  files their branches change stay untouched (R5): `studio-core` `project.rs`,
  `run.rs`, `error.rs`, `lib.rs`, `workspace.rs`, `project_tests.rs`,
  `bin/fake-engine.rs`, `bin/fake-emu.rs`, `fake_version.rs`; `studio-app`
  `lib.rs` (run panel, case settings, messages), `tests/gui.rs`;
  `crates/studio-core/tests/`; `crates/README.md`, `CHANGELOG.md`,
  `docs/TESTING.md`, `.github/`.

- 2026-12-26: F1 is the only performance change. Benchmark in the review
  report: median 5065 ms before, 6.69 ms after (5550-line netlist).
- 2026-12-26: new tickets 036 to 039 (next free numbers; 035 was created on `dev`
  2026-12-26).

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `crates/studio-app/src/editor.rs` `layout_job` | other (performance) | `line_of` from byte 0 for every token: quadratic in netlist size, every frame | fixed: line counter; benchmark before and after |
| F2 | `crates/studio-app/src/{checks,tests_panel}.rs` | duplication | `short_value` and `duration_text`: same "round to n significant digits, then `format_value`" code | fixed: one `significant` in `checks.rs` |
| F3 | `crates/studio-app/src/{checks,tests_panel}.rs` | duplication | PASS/FAIL/weak colour mapping in `verdict_color` and `cells` | kept: two enums with other states (`Error`, `Stopped`, `Queued`); mapping one to the other hides the meaning |
| F4 | `crates/studio-app/src/waveform.rs` `interact` | dead code | `*box_start = None` after `box_start.take()` | fixed: line removed |
| F5 | `crates/studio-app/src/{waveform,screenshot}.rs` | duplication | `crop` closure `px` = `screenshot::clamp_px` | fixed: `clamp_px` `pub(crate)` |
| F6 | `crates/studio-app/examples/screenshots.rs` | naming | literal `"LoHuWiKa Studio"`; constant `TITLE` exists | fixed |
| F7 | `crates/studio-app/tests/{checks,editor,library}.rs` | duplication | `wait_until`, `click`, `file_is_writable` copied per test file | kept: test crates share no module (decision of 023, F22 of 024) |
| F8 | `crates/studio-app/src/library.rs` | dead code | `LibraryPanel::new`, `Default`, `open_folder` used nowhere | kept: public API of the app crate |
| F9 | `crates/studio-app/src/library.rs` `curve_ui` | other (performance) | curve file read and parsed every frame while the part editor is open | kept: a cache changes when outside edits show (behaviour); no measured problem |
| F10 | `crates/studio-app/src/checks.rs` | bug | click on a check sets cursor 1 only; a time outside the zoomed view stays invisible (tests panel uses `focus`, which zooms) | new ticket 038 |
| F11 | `crates/studio-app/src/{editor,library,tests_panel}.rs` | naming | private repaint constants: `CHECK_REPAINT` 100 ms in editor, 50 ms in library | kept: private per module, names describe their use |
| F12 | `crates/studio-app/src/waveform.rs` `contents` | duplication | own file name code; `lib.rs` `file_name` differs for a path without name | kept: unifying changes the text in that case; `lib.rs` locked |
| F13 | `crates/studio-app/src/waveform.rs`, `tests_panel.rs`, `checks.rs`; `crates/studio-core/src/case_doc.rs` | missing test | pane mode and `NO_SIGNAL`; `OPEN_AT_FAILURE` hover; colours of `Unchecked`, `Error`, `Stopped`, `Queued`; `UNDO_MAX` cap; `line_of` | new ticket 039 |
| F14 | `crates/studio-core/src/wave/format.rs` | duplication | prefix lookup twice; "number, or number unit" three times | fixed: `prefix`, `join` |
| F15 | `crates/studio-core/src/import.rs` | naming | `".lohuwika.toml"` 4 times, `OLD_CASE_SUFFIX` = `TESTS_FILE_SUFFIX_OLD`; two equal `if` blocks in `split_name` | fixed: constants of `project_tests.rs`, one loop |
| F16 | `crates/studio-core/src/import.rs` | duplication | `FileKind::folder` repeats the folder names of `ImportButton::folder` | fixed: uses `ImportButton::folder` |
| F17 | `crates/studio-core/src/library/part.rs` `field_lines` | duplication | own `line_of` closure; `crate::line_of` exists | fixed |
| F18 | `crates/studio-core/src/library/live.rs` | dead code | `pub fn run_job` not exported, only used in `live.rs` | fixed: private |
| F19 | `crates/studio-core/src/library/check.rs` `find_libcheck`, `run.rs` `find_engine` | duplication | "first program name found in dirs" twice | kept: second copy in `run.rs` (locked by 006/009) |
| F20 | `crates/studio-core/src/engine_messages.rs` `line_number` | bug | Windows: `C:\p\lib\models.inc:4: error: bad (line 4)` splits after `C`; line of an included file marked in the case | new ticket 036 |
| F21 | `crates/studio-core/src/run_report.rs` `measure_times` | bug | `at  =  3m` (two spaces or tab) gives no time; only one space each side collapsed | new ticket 037 |
| F22 | `crates/studio-core/src/library/{part,live}.rs` | other (performance) | `is_modified` serialises the document twice per frame; `CheckJob::of` serialises twice | kept: needs a dirty flag (behaviour), no measured problem (F18 of 024) |
| F23 | `crates/studio-core/tests/*.rs` | duplication | poll loop and `exe` helper per test file | kept: as F7; files in `crates/studio-core/tests/` skipped (006) |
| F24 | `crates/studio-core/src/wave/result.rs` `unit_of` | dead code | exported, only used inside `result.rs` | kept: public API |
| F25 | `scripts/screenshots.sh` | other | header says wgpu adapter and Mesa llvmpipe; pictures come from `SoftwareRenderer` (no GPU) | fixed: comment |
| F26 | `crates/studio-app/tests/gui/waveform.rs` `speed_slow::waveform_redraw_wall_time` | other (load-sensitive test) | fails in local full runs under load (021: 19.7 ms, 006: 21.2 ms), passes alone; CI runs it alone (decision 029) | new ticket 040; test not changed |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` (before the 006 merge) | 430 passed, 0 failed, 7 ignored |
| `cargo test --workspace --release --locked --no-fail-fast` (`2ada25b`, with 006, load about 3) | 453 passed, 0 failed, 8 ignored; `speed_slow::waveform_redraw_wall_time ... ok` |

## Test changes

None.

## Open problems
