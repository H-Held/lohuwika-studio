# 021 - Report view: choose checks, export PDF, regenerate automatically

- Status: blocked
- Difficulty: medium (GUI over `mspice report`; watch state shown)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/021-report-view
- Merge into: dev
- Needs: studio#004 (runner on `dev`), MSpice#096 (`mspice report --pdf`, `--list-checks`, `--watch` on MSpice `dev`)
- Related: studio#014 (check results view)
- Decision: none
- Version impact: Y

## Goal

Henry wants PDF reports with a choice of checks, and automatic regeneration.
In Studio this is a checklist and one button.

## Requirements

- R1: Panel "Report": checklist of all checks from `mspice report
  --list-checks`, grouped by source; select all/none; search.
- R2: Selection saved to the project file `[report] checks/exclude`
  (same format as MSpice#096).
- R3: Button "Export PDF" runs `mspice report --pdf`; status shows path and
  result; button "Open" opens the PDF with the system viewer.
- R4: Toggle "Auto-regenerate" runs `mspice report --watch`; status shows
  the last regeneration line; turning it off ends the process within 2 s.

## Edge cases and errors

- No results yet: message `Run the project first` (MSpice E1302 mapped), export disabled.
- MSpice too old (no `report`): `STU210` `mspice <version> has no report command; need MSpice with ticket 096`.

## Affected areas

- `crates/studio-app`, `crates/studio-core/src/run.rs` (report runner), tests, `CHANGELOG.md`.

## Out of scope

- PDF rendering inside Studio.

## Decisions and assumptions

- 2026-12-11: STU210 to STU219 reserved (assumed).
