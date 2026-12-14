# 028 - Summary

- Result: done. Waveform panel: signal checkboxes left of the plot, cursor
  fields, `t1`/`t2`/`Δt`/`1/Δt` and the value table in their own column
  right of the plot (each column scrolls); time axis labels shifted inside
  the view at both ends; `1/Δt` with 4 significant digits and SI prefix
  (new `studio_core::si_value`); the result of a run still going is not in
  "Results" (new `RunControl::running_result`).
- `docs/img` regenerated: `waveform.png`, `about.png`,
  `social-preview.png` changed, `editor.png` same bytes. Looked at: table
  complete, `6.0 ms` label whole, `1/Δt = 250.0 Hz`.
- Base commit: `317605a` (`dev` at lock time).
- Version impact: Z
- Last complete progress: none (ticket done in one session, no `PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | R1 by layout: cursor column right of the plot, not only a scroll bar | old column already scrolled (floating scroll bar, invisible until hover); at 1000 px the table was hidden. Now 4 to 6 signals fit at default panel height; plot about 80 px narrower |
| 2026-12-14 | R2: each time label centred under its tick, clamped into the view rect; inner labels unchanged | simplest rule, also covers the left edge |
| 2026-12-14 | Test hook `WaveformPanel::time_axis_labels()` (text, rect of last frame) | painter text has no accessibility node; like `plot_rect` of 008 |
| 2026-12-14 | `si_value` in `studio-core` `wave/format.rs` | logic out of widgets; unit tests without window. Rounds to 4 digits first (999.96 Hz = `1.000 kHz`); beyond T stays T |
| 2026-12-14 | Only `1/Δt` changed; `t1`, `t2`, `Δt` and table stay exact CSV text | R3 names `1/Δt` only; 008 R5 wants exact values |
| 2026-12-14 | R4: filter the reserved result of the running run from the list | runner creates the file at start; after Stop or end it shows as before |
| 2026-12-14 | Pictures with LoHuWiKa build `ms-133` (LoHuWiKa `43bfb21`), as ordered | 013 used `abc8eaf`; result of the buck example may differ in digits |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: `waveform_cursor_table_visible_at_1600x1000` (all 4 rows inside 1600 x 1000); limit: `waveform_cursor_table_scrolls_when_too_long` (20 signals: last row hidden, visible after scroll) |
| C2 | pass: `waveform_last_time_label_inside_view` (`5.0 ms` and all labels inside the view); `waveform_inner_time_labels_not_shifted` (first and middle label centred on tick) |
| C3 | pass: `waveform_frequency_four_digits` (`1/Δt = 666.7 Hz`), core `si_value_four_digits_with_prefix` |
| C4 | pass: `waveform_frequency_zero_delta_is_dash` (`1/Δt = -`, no `inf`), core `si_value_no_number_is_dash` |
| C5 | pass: `result_listed_only_after_run_finished` (not listed while running) |
| C6 | pass: same test after finish; `result_listed_after_stop` |
| C7 | pass: `scripts/screenshots.sh --check`: `screenshot: two runs byte-identical` |

Fail before fix: C1 (old one-column layout restored for the run), C2 (clamp
removed), C5/C6 (`lib.rs` stashed) fail. C3 old text `666.6666666666666 Hz`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, Rust 1.97.0) | 275 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`, 1.100.1) | clean, exit 0 |
| `cargo fmt --all --check` (1.97.0 and 1.100.1) | clean |
| `LOHUWIKA_BIN=<ms-133 build>/lohuwika scripts/screenshots.sh` | `screenshot: two runs byte-identical`, `screenshot: docs/img updated` |
| `scripts/screenshots.sh --check` | `screenshot: two runs byte-identical` |

`speed_medium::waveform_redraw_20_signals_1e6_points` passed in the full
run; alone median 5.9 ms (limit 16 ms).

## Test changes

- TC-028-1: `waveform_cursor_delta_and_frequency` expects
  `1/Δt = 1.000 kHz` instead of `1/Δt = 1000 Hz` (R3). Own commit
  `6421e41` with trailer, comment at the test, `docs/TEST_CHANGES.md`. Board
  row "Test changes": by the caller on `dev` (board not touched here).

## Open points

- Archive move, board (incl. TC-028-1 row), `LOCK.md`: by the caller at merge.
