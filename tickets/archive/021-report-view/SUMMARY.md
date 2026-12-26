# 021 - Summary

## Result

- "Report" panel (`crates/studio-app/src/report_panel.rs`): checklist of
  `lohuwika report --list-checks` grouped by source, select all/none (shown
  checks), search (R1); selection saved as `[report] exclude` in the project
  file `<name>.lohuwika.toml` (R2); "Export PDF" (`--pdf results/report.pdf`)
  with the `report: wrote ...` line, "Open" with the system viewer (R3);
  "Auto-regenerate" (`--watch`) shows the last `report: ...` line, off ends
  the process at once (R4). No results: `Run the project first`, export
  disabled. Codes STU210 (no `report`), STU211, STU212.
- Logic `crates/studio-core/src/report.rs`, docs `docs/REPORT.md`, fake
  engine `report`/`--version`, new `docs/img`. Last complete
  progress: `PROGRESS.md` at `7be0b9a`.

## Decisions

- 2026-12-25: Project file = the only `*.lohuwika.toml` in the project folder
  (as studio#019); none: made as `<project name>.lohuwika.toml` on first
  write. Reason: LoHuWiKa#096 reads `[report]` only there.
- 2026-12-25: Studio keeps `[report] sources` entries under `results/` = the
  newest run report per case; other entries stay. Reason: LoHuWiKa reads JSON
  only in the project folder and `sources`; old runs would duplicate checks.
- 2026-12-25: Selection as `exclude` names; user patterns in `checks` and
  `exclude` stay where possible (`Selection::choose`). Reason: R2, C2, C8;
  no pattern guessing.
- 2026-12-25: Own glob in Studio with the documented rules of LoHuWiKa#096 to
  show the checklist state. Reason: LoHuWiKa has no API for the selected set.
- 2026-12-25: PDF at `results/report.pdf`; no export while watching.
- 2026-12-25: No `report` = usage error `unknown command 'report'` (exit 2).
- 2026-12-25: Watch off = kill and wait; LoHuWiKa's temporary PDF of the
  killed process is removed. Reason: `unsafe` is forbidden (no SIGINT).
- 2026-12-25: Small deviations: code in new `report.rs`, not `run.rs`; panel
  heading "PDF report" (menu button "Report"); exclude order = click order.

## Rejected approaches

- `lohuwika report results/` (no project file); copies with stable names.

## Tests

- `cargo test --workspace --release --locked --no-fail-fast` after merging
  `origin/dev` 8af525d (007): 433 passed, 1 failed, 7 ignored; the failed one
  is `speed_slow::waveform_redraw_wall_time` (load 8, median 19.7 ms); run
  alone (`docs/TESTING.md`): 3 of 3 passed. Dev 5be4a50: 395 passed, 0 failed.
- `--test report` in `-p studio-core`: 24 passed, 1 ignored (fake engine);
  in `-p lohuwika-studio`: 8 passed (GUI). Eval C1 to C9 both kinds.
- `LOHUWIKA_BIN=<LoHuWiKa dev 72edbaf2> cargo test --release --locked -p
  studio-core --test report -- --ignored`: 1 passed (real list, export,
  watch with a rerun after a limit change, off within 2 s). fmt, clippy
  `-D warnings`, `cargo deny check`: ok.
- Test changes: none.

## Open points

- Check names that occur in two sources get the source stem as prefix
  (LoHuWiKa); Studio stems contain the run time, so `exclude` of such a name
  does not survive a new run (possible LoHuWiKa ticket: netlist stem).
- "Open" not checked on Windows and macOS. Version impact: Y.
