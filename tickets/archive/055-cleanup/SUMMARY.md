# 055 - Summary

- Result: done. 16 findings: 5 fixed, 2 as new tickets (056, 057), 9 kept
  with reason. Refactor only: same GUI texts, error codes and messages,
  public API; no test file changed.
- Scope: 048, 050, 049, 051, 053, 046 (skipped by 047), and 052 (merged
  during this cleanup, by order of the coordinator).
- Base commit: `6c0375a` (`dev` at lock time); `dev` merged in at `2fbbafa`
  (052).
- Findings table (file, kind, result for every finding), changes, skipped
  files: [docs/reviews/2026-12-26-055-cleanup.md](../../../docs/reviews/2026-12-26-055-cleanup.md).
- Merged into: dev.
- Version impact: none. No CHANGELOG entry: impact none, and `CHANGELOG.md`
  is in a locked area (009).
- Last complete progress: commit `1f204a2`, `tickets/055-cleanup/PROGRESS.md`.

## Fixed

F1 `stimuli/mode.rs`: `RANDOM_POSITIONAL` and private `positional` for
`parse`, `gap` and `text`. F2 `stimuli/doc.rs`: private `form_error` for
`STU206`. F4 `stimuli/check.rs`: one exit of a finished check in `poll`.
F8, F9 `stimuli_panel.rs` (after the 052 merge): doc line of `errors_at` in
place, `form.gap()` bound once.

## New tickets

- [056](../../056-sweep-values-line-break/rd.md): a list sweep value with a line break and `\` or `"` changes on an edit (F6).
- [057](../../057-stimulus-draft-other-device/rd.md): a draft form stays after device removal, reload or project change (F7).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | 009's `Affected areas` (whole crates) taken as the files its branch changes | as cleanups 034, 042 and 047 |
| 2026-12-26 | 052's files skipped until its merge, then reviewed and F8, F9 fixed | R5; coordinator: 052 merged at `2fbbafa`, review it too |
| 2026-12-26 | F6 checked with a scratch test before the ticket, not committed | R3; a test of a bug belongs to its fix ticket |
| 2026-12-26 | No performance change, no benchmark | F15 changes behaviour (part file edits), no measured problem |

## Rejected approaches

- Shared `studio-core` method for "drive has a stimulus" (F10) and moving the
  draft logic out of the widget (F11): new public API.
- Passing the ranges into `Preview::range_text` (F16): changes a public
  signature for two short folds.

## Tests

| Command | Result (summary line) |
|---|---|
| `scripts/full-test.sh -j 4` (`61d5f57`, Linux, shared lock) | `full run: ok`; step 1: 43 binaries, 580 passed, 0 failed, 13 ignored; step 2: `speed_slow::waveform_redraw_wall_time ... ok`; step 3: 594 listed tests, none missing |
| `cargo test --release --locked -p studio-core --lib --test stimuli` (after F8, F9) | 17, 41 passed; 0 failed; 2 ignored |
| `cargo test --release --locked -p lohuwika-studio --lib --test stimuli` | 5, 13 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| GitHub Actions `rust` on the branch | all 5 jobs green at `61d5f57` (run 51942850755): Linux, macOS, Windows, real engine, dependencies |

## Test changes

None. No test merged or removed.

## Open points

- Kept findings to look at again: F3, F5, F10 to F16, and 047 F5, F7, F17,
  F19, F27 to F29.
- First CI run (51941646481, `bca2d70`, only `PROGRESS.md` on `dev`) was red on
  Windows: `progress::progress_rate` (`crates/studio-app/tests/gui/progress.rs:244`,
  slowest frame not under 50 ms). No code of this ticket; the next run passed.
  A timing test that can fail on a busy runner: worth a ticket if it repeats.
- Next cleanup: the files of 009 skipped here (report, "Skipped files").
