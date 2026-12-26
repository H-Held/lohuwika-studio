# 038 - Progress

Updated: 2026-12-26 03:45 UTC

## State

Fix done (b861aea). `WaveformPanel::cursor_to(t)` sets cursor 1 and pans the
view (span unchanged) so that `t` is in the middle when it is outside the
shown range (`TimeView::pan` keeps it inside the full range).
`ChecksPanel::show` calls it.

## Next step

Full run, then merge.

## Decisions and assumptions

- 2026-12-26: pan, not `focus`. Reason: the user chose the zoom; R2 keeps the
  range, and a pan keeps the span for R1 too.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test checks`, before the fix (6fd2891) | `test result: FAILED. 17 passed; 2 failed` (`click_outside_view_moves_view_038`, `click_near_end_keeps_view_inside_038`) |
| same, after the fix (b861aea) | `test result: ok. 21 passed; 0 failed` |

## Test changes

None.

## Open problems

None.
