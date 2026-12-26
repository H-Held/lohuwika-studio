# 052 - Progress

Updated: 2026-12-26 11:30 UTC

## State

Fix: `Preview::range_text` (`crates/studio-core/src/stimuli/mode.rs`) gives
`<low> .. <high> | <t0> .. <t1> s` with the first drawn time; the panel
(`crates/studio-app/src/stimuli_panel.rs`) shows it instead of its own text
with a fixed `0`. Tests in both `tests/stimuli.rs`.

## Next step

Full run (`scripts/full-test.sh`) under the shared lock, CI, merge.

## Decisions and assumptions

- 2026-12-26: label text built in `studio-core`, not in the widget. Reason:
  testable without a window (AGENTS.md).

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test stimuli`, panel fix reverted (local only) | `steps_preview_label_starts_at_first_time ... FAILED`; 10 passed, 1 failed |
| same with the fix | `test result: ok. 11 passed; 0 failed` |
| `cargo test --release --locked -p studio-core --test stimuli` | `test result: ok. 41 passed; 0 failed; 2 ignored` |

## Test changes

None.

## Open problems
