# 056 - Summary

## Result

A list sweep value with a line break, a tab or another control character now
reads back the same from the "values" line. `Sweep::values_text` quotes such a
value too and writes it with TOML escapes. The new private function
`basic_string` in `crates/studio-core/src/stimuli/doc.rs` escapes `\`, `"`,
line break (`\n`), tab (`\t`), carriage return (`\r`) and other control
characters (`\uXXXX`). `set_values_text(values_text())` gives the same values
for every string (R1). Values without control characters keep their line from
studio#050 (R2). Docs: `docs/STIMULI.md`. Changelog: Fixed.

## Decisions

- 2026-12-26: own escape function instead of `toml_edit` output. Reason:
  `toml_edit` may write a literal string (`'...'`), which `list_words` does
  not read (studio#050).
- 2026-12-26: DEL and the C1 controls (`char::is_control`) are written as
  `\uXXXX` too, because TOML forbids them raw in basic strings.

## Rejected approaches

None.

## Tests

New in `crates/studio-core/tests/stimuli.rs`:

- `list_values_with_control_characters_round_trip` (C1, negative)
- `list_values_with_line_breaks_kept_in_the_file` (C2, positive)
- `list_values_without_control_characters_as_before` (C3, positive)

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test stimuli`, fix reverted (local only) | `test result: FAILED. 42 passed; 2 failed; 2 ignored` (C1 and C2 failed) |
| same with the fix (required test) | `test result: ok. 44 passed; 0 failed; 2 ignored` |
| `scripts/full-test.sh -j 4`, merged with `origin/dev`, first run | `missing test in full run: compat::incompat_dialog_not_shown_for_missing_programs`. The test passed (`... ok`), but stderr of a parallel test (`error STU060: ...`) was on the same line, so `scripts/check-skips.sh` did not see the result line. Not caused by this ticket |
| same, second run, no change | `full run: ok`; 583 passed, 0 failed, 13 ignored; slow: 1 passed; 597 listed tests, none missing |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Open points

- `scripts/check-skips.sh` can report a passed test as missing when the
  stderr of another test is printed on the same line. Candidate for its own
  ticket (not done here: outside this ticket).

## Version impact

Z (bug fix).

Last complete `PROGRESS.md`: commit 63a4406.
