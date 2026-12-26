# 050 - Progress

Updated: 2026-12-26 10:30 UTC

## State

Fix in work: `Sweep::values_text` and `Sweep::set_values_text`
(`crates/studio-core/src/stimuli/doc.rs`); the panel uses them.

## Next step

Tests (fails before, passes after; negative), docs, CHANGELOG, full run.

## Decisions and assumptions

- 2026-12-26: values stay separated by spaces; a value with a space, a quote
  or no text is shown as a TOML string in quotes (`"1 k"`). Reason: lists
  without such values look and work exactly as before (R2); the quotes are
  the TOML form the user sees in the file. A `,` separator would turn a typed
  `1 2` into one string.

## Rejected approaches

- `,` separator: changes how typed values without spaces are split.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
