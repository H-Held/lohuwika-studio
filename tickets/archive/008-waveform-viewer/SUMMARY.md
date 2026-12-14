# 008 - Summary

- Result: done. Waveform panel (bottom) opens the result of a finished run,
  a clicked result or "Open result". Signal checkboxes (first 4 `v(...)`
  on), stacked panes (per unit / one / per signal), wheel and box zoom, pan,
  "Fit all", 2 cursors with exact CSV values, Δt, 1/Δt, min/max decimation,
  PNG export. Errors `STU070` to `STU073`. Use: [docs/WAVEFORMS.md](../../docs/WAVEFORMS.md).
- Core: `studio-core/src/wave/` (`read_result`, `Waveform`, `TimeView`,
  min/max pyramid, `write_png`). App: `studio-app/src/waveform.rs`;
  `lib.rs` only wires it in (field, 2 accessors, 3 calls, results list).
- Version impact: Y
- Last complete progress: `0bc8857`, `tickets/008-waveform-viewer/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Own painter, no `egui_plot` | full control of min/max decimation (R4); view logic testable in core; no new GUI crate |
| 2026-12-14 | New direct dependency `png` 0.18.1 (MIT OR Apache-2.0) in `studio-core` | PNG encoding; already in `Cargo.lock` through `eframe`/`image`; `THIRD_PARTY.md` row; `cargo deny` ok |
| 2026-12-14 | PNG = screenshot (`ViewportCommand::Screenshot`) cut to the view rect | exports exactly what is shown, with axes and text; tests answer the request with an image like eframe does |
| 2026-12-14 | Box zoom changes time only; value axis of each pane fits the visible data | oscilloscope habit; one rule for all panes |
| 2026-12-14 | Clicked cursor snaps to the nearest sample time; typed time stays as typed | shown time matches the shown value (R5) |
| 2026-12-14 | Line numbers = file lines, header = line 1 | C7 "line 50": rows of lines 2-49 (48 samples) stay |
| 2026-12-14 | Extra code `STU073` "expected N values, found M" | row with wrong cell count; `STU071` text "not a number" would be wrong there |
| 2026-12-14 | `.op` CSV (`name,value,unit`) gives `STU070` "operating point result (.op), no waveform" | LoHuWiKa writes it for `.op`; no time axis |
| 2026-12-14 | Header with time column only: "no data in result" | no signal to show; existing 004 test writes such a file |
| 2026-12-14 | Result read in the GUI thread | LoHuWiKa results are small; 1e6 rows x 7 columns parse in about 1 s. Background load = later ticket if needed |
| 2026-12-14 | Decimation on all cores (`std::thread::scope`), bars as one mesh per signal | serial min/max + line tessellation: 27 ms; now 7-13 ms median |
| 2026-12-14 | GUI tests in `tests/gui/waveform.rs`, `#[path]` module of `tests/gui.rs` | eval names `--test gui`; separate file eases the merge with 015 |

## Deviations

- Time class: C4 bench is in `speed_medium` as eval says, but takes
  1.06/1.08/1.31 s (median 1.08 s, release) = "fast" by WORKFLOW. Kept per
  eval; Henry may move it.
- Project view is not scrollable: with the waveform panel open, long project
  trees are cut in small windows (one test sets 1000x1000). Scroll area in
  `lib.rs` left out to keep the 015 merge small. Follow-up ticket suggested.

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: `waveform_opens_after_run_four_on`, `waveform_opens_via_open_result_and_list` |
| C2 | pass: `waveform_zoom_box_then_fit_all` (right-drag 1-2 ms, within 1 pixel; then exact full range); core `zoom_box_then_fit_all` |
| C3 | pass: `waveform_cursor_at_row_shows_csv_value`, `waveform_click_sets_cursor_on_sample`, core `cursor_value_equals_csv_value_at_every_row` (bit-equal, all 345 rows x 6 columns of real LoHuWiKa output) |
| C4 | pass: `speed_medium::waveform_redraw_20_signals_1e6_points`, frame + tessellation (no GPU), 1840 columns: median 7.3 / 13.4 / 7.5 ms (Linux laptop, 12 threads) |
| C5 | pass: `waveform_export_png_has_view_size` |
| C6 | pass: `waveform_without_header_shows_stu070`, core `csv_without_header_is_stu070` |
| C7 | pass: `waveform_not_a_number_keeps_rows`, core `not_a_number_keeps_rows_before` |
| C8 | pass: `waveform_header_only_shows_no_data` |
| C9 | pass: clippy clean (Rust 1.100.1, Docker) |
| C10 | pass: `waveform_opens_two_signals_no_empty_entries` |
| C11 | pass: `waveform_zoom_box_zero_width_unchanged`, core `zoom_box_zero_width_unchanged` |
| C12 | pass: `waveform_cursor_outside_data_shows_dash`, core `cursor_outside_data_has_no_value` |
| C13 | pass: core `spike_survives_decimation` (1 sample of 1e6, widths 333/1000/1920) |
| C14 | pass: `waveform_cursor_between_samples_nearest`, core `cursor_between_samples_takes_nearest` |
| C15 | pass: `waveform_export_unwritable_shows_stu072`, core `png_to_missing_folder_is_stu072` |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (Linux, Rust 1.97.0) | 213 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100.1, Docker `rust:1.100`) | clean |
| `cargo fmt --check` (1.97.0 and 1.100.1) | clean |
| `cargo deny --locked check` (0.22.2) | `advisories ok, bans ok, licenses ok, sources ok` |

Test data: `crates/studio-core/tests/data/results/`; `ladder.csv` is real
`lohuwika run` output of `tests/data/ladder.cir` (LoHuWiKa `dev`, 2026-12-08 build).

## Test changes

None. Old tests unchanged; `tests/gui.rs` only gets the module line.

## Open points

- Screenshot check by Henry: a run of `ladder.cir` opens the panel; 4
  voltages, cursor table, zoom box, PNG export look right. Not done by eye.
- C4 timing on slower CI machines: median was up to 13.4 ms under load
  (limit 16 ms). If CI fails: cache traces when the view does not change, or
  agree on a reference machine.
- C4 time class (see Deviations).
- Not merged: branch only, merge by the caller.
