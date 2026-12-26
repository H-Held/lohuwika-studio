# 038 - Progress

Updated: 2026-12-26 03:20 UTC

## State

Branch created. Plan: `WaveformPanel::cursor_to(t)` sets cursor 1 and pans the
view (span unchanged) so that `t` is in the middle when it is outside the
shown range. `ChecksPanel::show` calls it.

## Next step

Tests in `crates/studio-app/tests/checks.rs` (C1 to C3), fail first, then fix.

## Decisions and assumptions

- 2026-12-26: pan, not `focus`. Reason: the user chose the zoom; R2 keeps the
  range, and a pan keeps the span for R1 too.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
