# 050 - Progress

Updated: 2026-12-26 10:35 UTC

## State

Fix done: `Sweep::values_text` and `Sweep::set_values_text`
(`crates/studio-core/src/stimuli/doc.rs`); the panel uses them. Tests, docs
(`docs/STIMULI.md`) and CHANGELOG done.

## Next step

Full run (`scripts/full-test.sh`) under the shared lock, CI, merge.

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
| `cargo test --release --locked -p lohuwika-studio --test stimuli`, panel fix reverted (local only) | `list_sweep_values_with_spaces_kept ... FAILED`, `left: "1 k 2 k"`; 6 passed, 1 failed |
| same with the fix | `test result: ok. 7 passed; 0 failed` |
| `cargo test --release --locked -p studio-core --test stimuli` | `test result: ok. 31 passed; 0 failed; 2 ignored` |

## Test changes

None.

## Open problems
