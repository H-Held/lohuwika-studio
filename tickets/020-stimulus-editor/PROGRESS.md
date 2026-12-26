# 020 - Progress

Updated: 2026-12-26 07:00 UTC

## State

Resumed after LoHuWiKa#335 (project file format 1.0, `lohuwika check-project`) was merged into
LoHuWiKa `dev` (5887c918). New lock 20261226T064329Z-27700e63. `origin/dev` merged into the branch.
Engine built from LoHuWiKa `dev` (0077e8a9) outside the repository for local tests.

The first session stopped because the format did not exist yet (commit cc8c1ab of this file).

## Plan

- `studio-core::stimuli`: the project file as `toml_edit` document (edits keep all other bytes),
  devices, `stimulus`, `[[sweep]]`, `[tolerance]`; stimulus forms and preview curves;
  `lohuwika check-project --json` as validator (live, debounced, background thread).
- `studio-app`: panel "Stimuli".
- Tests: core (round trip, unknown keys, sweep text, preview), GUI (list, remove/cancel, field
  error disables save, syntax error read-only), `#[ignore]` tests against the real engine.

## Decisions and assumptions

- 2026-12-26: validation only by `lohuwika check-project --json` (no rules in Studio). Reason:
  AGENTS.md, one source of truth.
- 2026-12-26: interference sources of LoHuWiKa#104 are not stimulus modes of format 1.0
  (`stimulus` takes the `.stim` modes only). R2 "when present": not present, not offered.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
