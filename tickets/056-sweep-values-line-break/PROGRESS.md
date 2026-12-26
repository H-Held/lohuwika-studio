# 056 - Progress

Updated: 2026-12-26 12:00 UTC

## State

Fix in `crates/studio-core/src/stimuli/doc.rs`: `basic_string` writes the
quoted form with TOML escapes for `\`, `"`, line break, tab, carriage return
and `\uXXXX` for other control characters; a value with a control character
is quoted too. New tests in `crates/studio-core/tests/stimuli.rs`.

## Next step

Fails-before run, docs, CHANGELOG, full run, CI, merge.

## Decisions and assumptions

- 2026-12-26: own escape function instead of `toml_edit` output. Reason:
  `toml_edit` may write a literal string (`'...'`), which `list_words` does
  not read (studio#050).

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
