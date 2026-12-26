# 056 - Progress

Updated: 2026-12-26 12:05 UTC

## State

Fix in `crates/studio-core/src/stimuli/doc.rs`: `basic_string` writes the
quoted form with TOML escapes for `\`, `"`, line break, tab, carriage return
and `\uXXXX` for other control characters; a value with a control character
is quoted too. New tests in `crates/studio-core/tests/stimuli.rs`.

## Next step

Full run (`scripts/full-test.sh`) under the shared lock, CI, merge.

## Decisions and assumptions

- 2026-12-26: own escape function instead of `toml_edit` output. Reason:
  `toml_edit` may write a literal string (`'...'`), which `list_words` does
  not read (studio#050).

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test stimuli`, fix reverted (local only) | `list_values_with_control_characters_round_trip ... FAILED`, `list_values_with_line_breaks_kept_in_the_file ... FAILED`; 42 passed, 2 failed |
| same with the fix | `test result: ok. 44 passed; 0 failed; 2 ignored` |

## Test changes

None.

## Open problems
