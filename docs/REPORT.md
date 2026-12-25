# Report view

Studio#021. Chooses the checks of the PDF report, exports it with
`lohuwika report --pdf`, and keeps it fresh with `--watch`.

**Interface: LoHuWiKa spec.** Command line, project file `[report]`,
check names, sources and codes are defined by LoHuWiKa, not here:
[docs/api/report.md](https://github.com/H-Held/lohuwika/blob/dev/docs/api/report.md)
(LoHuWiKa#096). This file only says what Studio does with it. Engine-facing
code: `crates/studio-core/src/report.rs` only.

## Project file

- The only `<name>.lohuwika.toml` in the project folder, as for the
  [tests](TEST_RUNNER.md). None: Studio makes `<project name>.lohuwika.toml`
  when it first writes to it.
- Selection (R2): `[report] exclude` holds the names of deselected checks.
  `[report] checks` is not set by Studio; patterns of the user stay. A check
  that `checks` does not cover is added by name when it is selected.
  Deselected literal names leave `checks`; patterns that still match a chosen
  check stay. Exclude entries that match a chosen check go.
  "Select all" removes `exclude`. All other keys and comments stay.
- Sources: LoHuWiKa reads results only in the project folder and in
  `[report] sources`. Studio results are in `results/`. So Studio keeps the
  entries of `sources` that start with `results/`: the newest run report
  `results/<case stem>-<time>.json` of every case in `cases/`. Other entries
  stay, in front. Studio writes the file only when this changes, before every
  list, export and watch start, and after a run.

## Panel

- Menu bar button "Report" opens the panel "PDF report" (right). Opening reads the checks
  again (`lohuwika report <project file> --list-checks`).
- Checklist grouped by source file, sorted. "Refresh", "Select all",
  "Select none" (both act on the checks the search shows), "Search" (part of
  the name, case ignored).
- "Export PDF": `lohuwika report <project file> --pdf results/report.pdf`.
  The status shows the line `report: wrote <file> (<n> checks, <m> FAIL)`.
  Disabled while checks are read, with no check selected, during an export
  and while "Auto-regenerate" is on.
- "Open": the PDF with the system viewer (`xdg-open`, `open`, `explorer`).
- "Auto-regenerate": `lohuwika report <project file> --pdf
  results/report.pdf --watch`. The status shows the last `report: ...` line
  (`wrote`, `regenerated`, `regeneration failed`). A selection change writes
  the project file, so LoHuWiKa regenerates. A finished run puts its report
  into `sources`, so LoHuWiKa regenerates. Off ends the process at once
  (kill, then wait); a temporary PDF of the killed process is removed.
  Another project or closing Studio ends it too.

## Messages

| Case | Text |
|---|---|
| No results (LoHuWiKa E1302) | `Run the project first`; export disabled |
| No check selected | `Select at least one check`; export disabled |
| STU210 | `lohuwika <version> has no report command; need LoHuWiKa with ticket 096` (usage error `unknown command 'report'`, version from `lohuwika --version`) |
| STU211 | `lohuwika report failed: <error line of lohuwika>` (other exit codes, e.g. E1300, E1304, E1305) |
| STU212 | `cannot read the report selection in <file>: <reason>` (invalid TOML, `[report]` not a table, `checks`/`exclude` not a list of strings); the file is not written |

## Limits

- Check names that occur in two sources get the source file stem as prefix
  (LoHuWiKa). Studio run reports have the run time in their name, so such a
  prefixed name changes with every run, and a saved `exclude` entry for it no
  longer matches.
