# 060 - Summary

- Result: done. 13 findings: 4 fixed (F1, F2, F5, F6), 1 new ticket (F3:
  061), 8 kept with reason. Refactor only: same GUI texts, error codes and
  messages, public API; no test file changed.
- Scope: 056, 057, 054, 058, 059, the code they call, and the kept findings
  of cleanups 055 and 047.
- Base commit: `78025af` (`dev` at lock time); `dev` merged in at `82ce400`
  (only `tickets/`: ticket 061).
- Findings table (file, kind, result for every finding), changes, benchmark,
  skipped files: [docs/reviews/2026-12-26-060-cleanup.md](../../../docs/reviews/2026-12-26-060-cleanup.md).
- Version impact: none. No CHANGELOG entry: impact none, and `CHANGELOG.md`
  is in a locked area (009).
- Last complete progress: commit `b1ca3ee`, `tickets/060-cleanup/PROGRESS.md`.

## Fixed

F1 `stimuli_panel.rs`: draft logic of 049 and 057 in a private type
`Drafts`. F2: one private `forget_edits` for `load` and "Reload". F5
`docs/STIMULI.md`: one line rewrapped. F6 `scripts/full-test.sh`: comment.

## New tickets

- [061](../../061-new-drive-other-device/rd.md): the typed drive name stays with the device index after removal, reload or project change (F3).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | 009's `Affected areas` (whole crates) taken as the files its branch changes | as cleanups 034, 042, 047, 055 |
| 2026-12-26 | F1 as a private type in `studio-app` | 055 F11 was kept because a `studio-core` type is new public API; a private one needs none |
| 2026-12-26 | F3 checked with a scratch GUI test first, not committed | R3; the test belongs to ticket 061 |
| 2026-12-26 | F7 (duplicate test, 056 C3) kept, no test change | one of its three lines is not checked exactly the same elsewhere |
| 2026-12-26 | No performance change | `scripts/check-skips.sh` takes 0.132 s (median of 5) on a real full run |

## Rejected approaches

- Fix F3 here: a bug fix changes behaviour (R3). Remove 056 C3 (F7).

## Tests

| Command | Result (summary line) |
|---|---|
| `scripts/full-test.sh -j 4` (`82ce400`, Linux, shared lock) | `full run: ok`; step 1: 42 binaries, 603 passed, 0 failed, 13 ignored; step 2: `progress_rate_wall_time ... ok`, `waveform_redraw_wall_time ... ok`; step 3: 618 listed tests, none missing |
| `cargo test --release --locked -p lohuwika-studio --lib --test stimuli` (after F1, F2) | 5 passed; 19 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| GitHub Actions `rust` on the branch | all 5 jobs green at `82ce400` (run 51952409725): Linux, macOS, Windows, real engine, dependencies |

## Test changes

None. No test merged or removed.

## Open points

- Kept findings to look at again: F4, F7 to F13 of this cleanup; 055 F3,
  F5, F10, F12 to F16; 047 F5, F7, F17, F19, F27 to F29.
- Decision `2026-12-26-058-ci-wall-time-step` (F11) is open.
- Next cleanup: the files of 009 skipped here (report, "Skipped files").
