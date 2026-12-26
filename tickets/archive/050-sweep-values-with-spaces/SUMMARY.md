# 050 - Summary

- Result: done. A list sweep value with a space, a quote or no text is shown
  in quotes as a TOML basic string (`"1 k"`), so an edit of the "values" line
  keeps it one value. Before, `values = ["1 k", "2 k"]` became
  `[1, "k", 2, "k"]` on the first edit. Values without spaces are shown and
  split as before.
- Code: `Sweep::values_text` and `Sweep::set_values_text`
  (`crates/studio-core/src/stimuli/doc.rs`), used by the panel
  (`crates/studio-app/src/stimuli_panel.rs`). Docs: `docs/STIMULI.md`.
- Merged into: dev.
- Version impact: patch (Z), CHANGELOG under "Fixed".
- Last complete progress: commit `ef70251`, `tickets/050-sweep-values-with-spaces/PROGRESS.md`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | Values stay separated by spaces; quotes only for values with a space, a quote or no text | R2: lists without such values look and split exactly as before; the quotes are the TOML form of the file |
| 2026-12-26 | Quotes written by Studio (`\` and `"` escaped), read back as a TOML basic string; a quote without its end takes the rest of the line; bad escapes keep the raw text | `toml_edit` writes a text with `"` as a literal string (`'...'`), which a basic-string reader would not take back |
| 2026-12-26 | Logic in `studio-core` as methods of `Sweep`, no new export | testable without a window; fewer conflicts with 048 in `mod.rs` and `lib.rs` |

## Rejected approaches

- `,` as separator: a typed `1 2` would become one string; changes R2.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test stimuli`, panel fix reverted (local only) | `list_sweep_values_with_spaces_kept ... FAILED` (`left: "1 k 2 k"`); 6 passed, 1 failed |
| same with the fix | `test result: ok. 7 passed; 0 failed` |
| `cargo test --release --locked -p studio-core --test stimuli` | `test result: ok. 31 passed; 0 failed; 2 ignored` (before the 048 merge) |
| `scripts/full-test.sh -j 4` (`5147ac8`, with 048, Linux) | `full run: ok`; step 1: 568 passed, 0 failed, 13 ignored; step 2: `speed_slow::waveform_redraw_wall_time ... ok`; step 3: 582 listed tests, none missing |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| GitHub Actions `rust` on the branch (`169979a`, run 51935110060) | all 5 jobs green: Linux, macOS, Windows, real engine, dependencies |

New tests: core `list_values_with_spaces_stay_one_value`,
`list_values_without_spaces_unchanged` (R2), `list_values_quotes_and_limits`
(negative: escapes, empty value, open quote, blank line); app
`list_sweep_values_with_spaces_kept` (C1, fails before),
`list_sweep_values_without_spaces_unchanged` (C2).

## Test changes

None. Only new tests.

## Open points

- Seen, not part of this ticket: every panel field is drawn from the
  document each frame, so a separator typed at the end of the "values" line
  (`1 ` before `2`) is gone in the next frame; a new value is added by
  typing it with its space in one edit (paste) or in the middle. Same cause
  as 049 (form state not kept); a fix for 049 should cover this field too.
