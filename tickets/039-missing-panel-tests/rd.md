# 039 - Missing tests for waveform panes, test runner and editor details

- Status: in-progress
- Difficulty: easy (tests only)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#034)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/039-missing-panel-tests
- Merge into: dev
- Needs: none
- Related: 008, 014, 015, 019, 034
- Decision: none
- Version impact: none

## Goal

Some behaviour of 008, 014, 015 and 019 has no test, so a change could break
it unseen. Found by cleanup studio#034 (finding F13).

## Requirements

- R1: waveform panel: switching between one pane and a pane per signal
  (`PaneMode`, `crates/studio-app/src/waveform.rs`) is tested, positive and
  negative.
- R2: waveform panel: all signals turned off shows the `NO_SIGNAL` text.
- R3: test runner view: the `OPEN_AT_FAILURE` hover text of a failing row.
- R4: colours: `verdict_color(Verdict::Unchecked)` (weak `-` row) and the test
  row colours of `Error`, `Stopped`, `Queued`.
- R5: `CaseDoc` undo keeps at most `UNDO_MAX` steps; the oldest is dropped
  (`crates/studio-core/src/case_doc.rs`).
- R6: `line_of` (`crates/studio-core/src/case_doc.rs`): first line, after a
  line end, offset past the end.

## Edge cases and errors

- Only new tests. A test that fails shows a bug: new ticket, not a test
  change.

## Affected areas

- `crates/studio-app/tests/`, `crates/studio-core/tests/case_doc.rs`.

## Out of scope

- Product code.

## Decisions and assumptions

- 2026-12-26: found in cleanup studio#034; adding tests is not part of a
  cleanup (R4 of 034).
