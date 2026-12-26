# 052 - Progress

Updated: 2026-12-26 11:25 UTC

## State

Fix: `Preview::range_text` (`crates/studio-core/src/stimuli/mode.rs`) gives
`<low> .. <high> | <t0> .. <t1> s` with the first drawn time; the panel
(`crates/studio-app/src/stimuli_panel.rs`) shows it instead of its own text
with a fixed `0`. Tests in both `tests/stimuli.rs`.

## Next step

Docs, CHANGELOG, full run, CI, merge.

## Decisions and assumptions

- 2026-12-26: label text built in `studio-core`, not in the widget. Reason:
  testable without a window (AGENTS.md).

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
