# 021 - Report view: choose checks, export PDF, regenerate automatically

- Status: in-progress
- Difficulty: medium (GUI over `lohuwika report`; watch state shown)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/021-report-view
- Merge into: dev
- Needs: none (done: studio#004 runner on `dev`; LoHuWiKa#096 `lohuwika report --pdf`, `--list-checks`, `--watch` on LoHuWiKa `dev`)
- Related: studio#014 (check results view)
- Decision: none
- Version impact: Y

## Goal

Henry wants PDF reports with a choice of checks, and automatic regeneration.
In Studio this is a checklist and one button.

## Requirements

- R1: Panel "Report": checklist of all checks from `lohuwika report
  --list-checks`, grouped by source; select all/none; search.
- R2: Selection saved to the project file `[report] checks/exclude`
  (same format as LoHuWiKa#096).
- R3: Button "Export PDF" runs `lohuwika report --pdf`; status shows path and
  result; button "Open" opens the PDF with the system viewer.
- R4: Toggle "Auto-regenerate" runs `lohuwika report --watch`; status shows
  the last regeneration line; turning it off ends the process within 2 s.

## Edge cases and errors

- No results yet: message `Run the project first` (LoHuWiKa E1302 mapped), export disabled.
- LoHuWiKa too old (no `report`): `STU210` `lohuwika <version> has no report command; need LoHuWiKa with ticket 096`.

## Affected areas

- `crates/studio-app`, `crates/studio-core/src/run.rs` (report runner), tests, `CHANGELOG.md`.

## Out of scope

- PDF rendering inside Studio.

## Decisions and assumptions

- 2026-12-11: STU210 to STU219 reserved (assumed).
