# 034 - Summary

- Result: done. 26 findings: 11 fixed, 5 as new tickets (036 to 040), 10
  kept with reason. Refactor only: same GUI texts, error
  codes and messages; no test file changed.
- Scope: 008, 013, 014, 015, 019, 025, 026, 027, 028, 029, 030, 031, 033.
  007 and 021 were merged after 034 was created: not in scope, they count for
  the next cleanup.
- Base commit: `e219226` (`dev` at lock time).
- Findings table (file, kind, result for every finding), changes, benchmark,
  skipped files: [docs/reviews/2026-12-26-034-cleanup.md](../../../docs/reviews/2026-12-26-034-cleanup.md).
- Version impact: none (F1 only makes the editor faster). No CHANGELOG
  entry: impact none, and `CHANGELOG.md` was in locked areas.
- Last complete progress: commit `1eb6203`, `tickets/034-cleanup/PROGRESS.md`.

## Fixed

F1 linear `layout_job`, F2 `significant`, F4 dead assignment, F5 `clamp_px`,
F6 `TITLE`, F14 `prefix`/`join`, F15 suffix constants, F16 folder names, F17
`crate::line_of`, F18 `run_job` private, F25 script comment.

## New tickets

- [036](../../036-windows-include-line/rd.md): Windows: line of an included file is marked in the case (F20, bug).
- [037](../../037-meas-at-spaces/rd.md): check times: `at` with more than one space or a tab is not found (F21, bug).
- [038](../../038-checks-cursor-out-of-view/rd.md): check results: click on a time outside the zoomed view shows no cursor (F10, bug).
- [039](../../039-missing-panel-tests/rd.md): missing tests (F13).
- [040](../../040-wall-time-full-run/rd.md): wall-time redraw test fails in local full runs under load (F26); test not changed.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | Files of locked tickets 006, 009, 032 skipped (list in the report) | R5; 006 merged while 034 ran, its files stayed skipped |
| 2026-12-26 | F1 the only performance change; benchmark median 5065 ms before, 6.69 ms after (5550-line netlist, 5 runs) | per frame work was quadratic; output identical (`tokens` never spans two lines) |
| 2026-12-26 | New tickets numbered 036 to 040 | 035 was created on `dev` while 034 ran; first numbering 035 to 038 renamed |
| 2026-12-26 | No shared test helper module (F7, F23) | decision of 023, F22 of 024 |
| 2026-12-26 | Review partly by two read-only helper agents; every finding checked against the code before it was listed | 13 tickets of code |

## Rejected approaches

- `verdict_color` for test rows (F3): other enum states; the mapping would hide the meaning.
- Markers `// alter-name-fallback` on the new uses in `import.rs`: rustfmt moves them to their own line; the constant keeps its marker.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (`2ada25b`, includes 006, Linux, load about 3) | 453 passed, 0 failed, 8 ignored; `speed_slow::waveform_redraw_wall_time ... ok` |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` (before the 006 merge) | 430 passed, 0 failed, 7 ignored |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

After `2ada25b` only `tickets/` and the review report (Markdown) changed.

## Test changes

None. No test merged or removed.

## Open points

- Kept findings to look at again: F8, F24 (dead public items), F9, F22
  (performance with a benchmark first), F12, F19 (files were locked).
- Next cleanup: 007, 021, 006, and the files skipped here.
