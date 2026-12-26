# 020 - Progress

Updated: 2026-12-26 07:30 UTC

## State

Resumed after LoHuWiKa#335 (project file format 1.0, `lohuwika check-project`) was merged into
LoHuWiKa `dev` (5887c918). New lock 20261226T064329Z-27700e63. `origin/dev` merged into the branch.
Engine built from LoHuWiKa `dev` (0077e8a9) outside the repository for local tests.

The first session stopped because the format did not exist yet (commit cc8c1ab of this file).

Done: core model, check, previews, panel, docs, tests. Next: full run, merge.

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
- 2026-12-26: check copy `.studio-check-<pid>-<n>.lohuwika.toml` next to the project file,
  removed after the check. Reason: `check-project` resolves netlist, KiCad netlist and stimulus
  files relative to the project file. Studio's `tests_file` skips these names. Rejected: temp
  folder with rewritten paths (changes the checked content).
- 2026-12-26: Save only when the check of the current text is done and no problem is in
  `devices`, `sweep`, `tolerance`, except E1500 (unknown keys stay, R4). Other problems are
  listed and do not block. Engine missing: Save waits.
- 2026-12-26: preview drawn by Studio (display only, no validation): constant, steps, ramp, sine
  computed; pwl and profile from the CSV without unit conversion; random as mean and
  mean ± sigma, because the series needs the engine's generator and LoHuWiKa has no command
  that evaluates a stimulus without a run.
- 2026-12-26: libraries for the check: LoHuWiKa `library/` next to the programs plus project
  `libraries/` with `library.toml`.
- 2026-12-26: interference sources of LoHuWiKa#104 are not stimulus modes of format 1.0
  (`stimulus` takes the `.stim` modes only). R2 "when present": not present, not offered.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release -p studio-core --locked -- --skip speed_medium --skip speed_slow` | all ok; `--test stimuli`: 28 passed; 0 failed; 2 ignored |
| `LOHUWIKA_BIN=... LOHUWIKA_REPO=... cargo test --release -p studio-core --test stimuli -- --ignored` (LoHuWiKa dev 0077e8a9) | 2 passed; 0 failed |
| `cargo test --release -p lohuwika-studio --test stimuli` | 5 passed; 0 failed |

## Test changes

None.

## Open problems

- `lohuwika test` from the Tests panel passes no `--library`; projects with devices give E1516
  there (studio#019 code, not this ticket).
