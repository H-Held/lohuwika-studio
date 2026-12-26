# 042 - Summary

- Result: done. 18 findings: 5 fixed, 2 as new tickets (043, 044), 11 kept
  with reason. Refactor only: same GUI texts, error codes and messages; no
  test file changed.
- Scope: 005, 022, 032, 037, 038, and 006, 007, 021 (board note).
- Base commit: `d09f8e5` (`dev` at lock time).
- Findings table (file, kind, result for every finding), changes, skipped
  files: [docs/reviews/2026-12-26-042-cleanup.md](../../../docs/reviews/2026-12-26-042-cleanup.md).
- Version impact: none. No CHANGELOG entry: impact none, and `CHANGELOG.md`
  was in locked areas (009, 036).
- Last complete progress: commit `b53a650`, `tickets/042-cleanup/PROGRESS.md`.

## Fixed

F1 `each_line` in `live.rs`, F2 `unknown_option` for progress and threads,
F3 `report::joined` in `project_tests.rs`, F4 one `match` in
`report_panel.rs`, F5 live status text only where shown.

## New tickets

- [043](../../043-run-after-finish-race/rd.md): run test race: a short fake run can end before the first poll (F10, test bug; seen by 005).
- [044](../../044-live-start-hover-text/rd.md): Live panel: disabled start says "Select a case first" also while running (F11, bug).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | 009's `Affected areas` (whole crates) taken as the files its branch changes, plus `CHANGELOG.md` | as cleanup 034; otherwise nothing is left to clean |
| 2026-12-26 | Files of locked tickets 009, 035, 036, 039, 040 skipped (list in the report); read for bugs only | R5. 036 and 039 merged while 042 ran; their files stayed skipped |
| 2026-12-26 | No performance change, no benchmark | F14, F17 need behaviour changes; no measured problem |
| 2026-12-26 | F6 kept | one copy needs a new public item of `studio-core` |
| 2026-12-26 | F12 no shared test helper module | decision of 023, F7 and F23 of 034 |

## Rejected approaches

- Fixing the race in `run_after_finish` here: a test change for a test bug
  belongs in its own ticket (043).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (`f551b29`, includes 036 and 039, Linux) | 39 binaries: 519 passed, 0 failed, 10 ignored; `speed_slow::waveform_redraw_wall_time ... ok` |
| `cargo test --release --locked -p studio-core --lib --test live --test progress --test threads --test project_tests --test report` (before the dev merge) | 17, 18, 11, 19, 24, 11 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

After `f551b29` only `tickets/` changed.

## Test changes

None. No test merged or removed.

## Open points

- Kept findings to look at again: F7, F8 (`report.rs`, locked by 035), F9,
  F15, F16, F18 (locked by 009), F13, F14, F17.
- Next cleanup: the files skipped here.
