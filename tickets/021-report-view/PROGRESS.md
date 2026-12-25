# 021 - Progress

Updated: 2026-12-26 00:15 UTC

## State

Core (`crates/studio-core/src/report.rs`), fake engine `report`, core tests
green. Panel `crates/studio-app/src/report_panel.rs` and GUI tests written;
GUI tests running. Docs `docs/REPORT.md`, CHANGELOG done.

## Next step

GUI tests green, then full run under the machine lock, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-25: Project file = the only `*.lohuwika.toml` in the project folder
  (as studio#019); none: Studio makes `<project name>.lohuwika.toml` on first
  write. Reason: LoHuWiKa#096 reads `[report]` only there.
- 2026-12-25: Studio keeps `[report] sources` entries under `results/`: the
  newest run report per case. Reason: LoHuWiKa reads JSON only in the project
  folder itself and in `sources`; all historic runs would duplicate checks.
- 2026-12-25: Selection stored as `exclude` names; user patterns kept
  (`Selection::choose`). Reason: R2 and eval C2/C8; patterns in `checks`
  must match a check (E1300), so Studio never writes patterns.
- 2026-12-25: Own glob in Studio (same rules as LoHuWiKa docs) to show the
  state of the checklist. Reason: no LoHuWiKa API gives the selected set.
- 2026-12-25: PDF at `results/report.pdf`. Export disabled while watching
  (one writer).
- 2026-12-25: Engine without `report` detected by its usage error `unknown
  command 'report'` (exit 2); version from `lohuwika --version`.
- 2026-12-25: Watch off = kill and wait; temporary PDF of LoHuWiKa removed.
  Reason: no `unsafe` (signals) allowed; kill is immediate.
- 2026-12-25: Report code in new module `report.rs`, not `run.rs`
  (affected areas named `run.rs`): run.rs already holds the case runner.
- 2026-12-25: New codes STU210 (too old), STU211 (report failed), STU212
  (selection unreadable).

## Rejected approaches

- `lohuwika report results/`: ignores the project file; every old run is a
  source.
- Copying results to stable names: extra files, double data.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test report` | 24 passed; 0 failed; 1 ignored |
| `LOHUWIKA_BIN=<engine> cargo test --release --locked -p studio-core --test report -- --ignored` | 1 passed (real LoHuWiKa dev 72edbaf2) |

## Test changes

None.

## Open problems

- Duplicate check names across sources get the run file stem (with time) as
  prefix (LoHuWiKa); excludes of such names do not survive a new run.
