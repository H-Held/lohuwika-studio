# 044 - Summary

## Result

The hover text of a disabled "Start Monte Carlo" names the real reason.

- R1: no case: `Select a case first` (as before).
- R2: case selected, stream running: `A Monte Carlo stream is running. Stop
  it first` (`STREAM_RUNNING`).
- R3: case selected, engine `Incompatible` or `Unknown`: the engine message of
  the version check (studio#007), for example `LoHuWiKa engine 2.0 is not
  compatible ... (STU060)`.
- R4: `start_hover_text(case_selected, running, engine_block)` in
  `crates/studio-app/src/live_panel.rs` chooses the text, or `None` when the
  button is enabled. The widget only shows it.

`LivePanel::show` takes the engine message (`Option<&str>`) instead of
`blocked: bool`; `App` passes `Status::message()` when `Status::blocks()`.

## Decisions

- 2026-12-26: Order: no case, then running stream, then engine. No case with a
  blocked engine gives `Select a case first` (edge case of `rd.md`). Reason:
  the status-bar badge already shows the engine message, and a case is needed
  anyway.
- 2026-12-26: The running text says "stream". Reason: `is_running` is also
  true for an attached stream; the button is "Stop stream".
- 2026-12-26: Fallback `ENGINE_BLOCKED` (`The LoHuWiKa engine cannot run`) for
  a blocking status without a message. Not reachable today: `Incompatible`
  and `Unknown` always carry an error.
- 2026-12-26: The reason function stays in studio-app, not studio-core. It
  only chooses GUI texts, next to the other panel constants.
- 2026-12-26: Full run with `scripts/full-test.sh` (on `dev` since
  studio#040, docs/TESTING.md "Full run"), a superset of `cargo test
  --workspace --release --locked`.

Rejected approach: keep `blocked: bool` and a fixed engine text. The engine
message of studio#007 says what is wrong and what to do.

## Tests

`crates/studio-app/tests/live.rs`: `start_hover_without_case_selects_case`
(C1, positive), `start_hover_while_running_names_stream` (C2, negative),
`start_hover_engine_incompatible_names_engine` (C3, negative, fake prober with
engine API 2.0), `start_hover_text_reasons` (C4, positive, every case and the
edge cases). The GUI tests fail at once when `Select a case first` appears.

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test live`, before the fix (new tests and constants only) | `test result: FAILED. 8 passed; 2 failed` (C2, C3: `wrong hover text "Select a case first"`) |
| same, after the fix | `test result: ok. 11 passed; 0 failed` |
| `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo deny check` | ok; `Finished`; `advisories ok, bans ok, licenses ok, sources ok` |
| `scripts/full-test.sh -j 2` (after merge of `dev` at `ac69db2`) | `full run: ok`; 522 passed, 0 failed, 10 ignored; `speed_slow` alone: 1 passed; 533 tests listed |

Test changes: none. `setup` of `live.rs` now calls the new `setup_with(None)`
with the same steps.

Open point: the "Run" button in `lib.rs` has no hover text when disabled
(out of scope).

Version impact: Z (bug fix). Last complete `PROGRESS.md`: commit `5ad9667`.
