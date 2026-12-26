# 044 - Progress

Updated: 2026-12-26 07:25 UTC

## State

Fix and tests done. Next: checks, full run and merge.

## Next step

Full run (`hold.sh studio-044`), SUMMARY.md, archive, merge into `dev`.

## Decisions and assumptions

- 2026-12-26: Reason function `start_hover_text` in `live_panel.rs`
  (studio-app, exported), not in studio-core. Reason: it only chooses GUI
  texts; the panel constants live there.
- 2026-12-26: Order: no case, then running stream, then engine. No case and
  engine blocked gives `Select a case first`: the status-bar badge already
  shows the engine message, and a case is needed in any case.
- 2026-12-26: Running text `A Monte Carlo stream is running. Stop it first`.
  `is_running` is also true for an attached stream, so the text says
  "stream", like the button "Stop stream".
- 2026-12-26: `show` takes the engine message (`Option<&str>`) instead of
  `blocked: bool`. Fallback `ENGINE_BLOCKED` when a blocking status has no
  message (not reachable today: `Incompatible` and `Unknown` carry an error).

## Ideas

## Rejected approaches


## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test live`, before the fix (new tests and constants only) | `test result: FAILED. 8 passed; 2 failed` (C2, C3: `wrong hover text "Select a case first"`) |
| same, after the fix | `test result: ok. 11 passed; 0 failed` |

## Test changes

None. New tests; `setup` of `live.rs` now calls a new `setup_with(None)`, same steps.

## Open problems
