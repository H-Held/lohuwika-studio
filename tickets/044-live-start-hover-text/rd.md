# 044 - Live panel: disabled start says "Select a case first" also while running

- Status: in-progress
- Difficulty: easy (one button, GUI texts)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#042)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/044-live-start-hover-text
- Merge into: dev
- Needs: none
- Related: 022, 007, 042
- Decision: none
- Version impact: Z (bug fix)

## Goal

The hover text of a disabled "Start Monte Carlo" button names the real
reason.

Found by cleanup studio#042. `crates/studio-app/src/live_panel.rs`
`LivePanel::contents` disables the button when no case is selected, when an
analysis runs, or when the engine check blocks runs (studio#007). The hover
text is always `SELECT_CASE` (`Select a case first`), also when a case is
selected.

## Requirements

- R1: No case selected: hover text `Select a case first` (as today).
- R2: Case selected, analysis running: no `Select a case first`. A text
  that names the running analysis, or no hover text.
- R3: Case selected, engine blocked (`Incompatible` or `Unknown`): no
  `Select a case first`. A text that names the engine, for example the
  engine status message of studio#007.
- R4: The reason is chosen in a function outside the widget code, testable
  without a window.

## Edge cases and errors

- No case and engine blocked: say `Select a case first` or the engine
  reason; record the choice.

## Affected areas

- `crates/studio-app/src/live_panel.rs`, `crates/studio-app/tests/live.rs`, `CHANGELOG.md`.

## Out of scope

- Other buttons and panels.

## Decisions and assumptions

- 2026-12-26: found by reading the code in cleanup studio#042; not seen by a
  user yet.
