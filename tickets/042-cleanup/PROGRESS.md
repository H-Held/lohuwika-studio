# 042 - Progress

Updated: 2026-12-26 06:46 UTC

## State

Review and refactor done. Base commit: `d09f8e5` (`dev` at lock time).
New tickets 043 and 044 are on `dev` (`5dd17fc`). Full run green on
`f551b29` (dev with 036 and 039 merged in).

## Next step

SUMMARY, archive, merge into `dev`.

## Scope

Tickets 005, 022, 032, 037, 038, and 006, 007, 021 (board note). Code they
added or changed, and code they call.

Skipped (R5), files of locked tickets: 009 (branch diff), 035, 036, 039, 040:

- `crates/studio-core/src/`: `run.rs`, `error.rs`, `lib.rs`, `compat.rs`,
  `probe.rs`, `cosim.rs`, `wave/result.rs`, `bin/fake-engine.rs`,
  `bin/fake-emu.rs` (009); `report.rs` (035); `engine_messages.rs` (036).
- `crates/studio-core/tests/`: `cosim.rs`, `probe.rs`, `wave.rs` (009);
  `report.rs` (035); `case_doc.rs` (036, 039).
- `crates/studio-app/src/`: `lib.rs`, `editor.rs`, `firmware.rs` (009).
- `crates/studio-app/tests/` (039; 009 too).
- `CHANGELOG.md`, `README.md`, `crates/README.md`, `docs/FIRMWARE.md`,
  `docs/img/` (009); `docs/TESTING.md`, `scripts/check-skips.sh`,
  `scripts/full-test.sh` (009, 040). `.github/` is protected.

Locked files were read for bugs; findings there are kept.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `crates/studio-core/src/live.rs` `send_lines`, `TcpFeed::connect` | duplication | same `read_until` loop twice; the `Interrupted` arm is dead (`read_until` retries it itself) | fixed: one `each_line` |
| F2 | `crates/studio-core/src/{progress,threads}.rs` | duplication | `progress_unsupported` and `threads_unsupported`: same "exit 2 and a line with `unknown option` and the option" | fixed: one `unknown_option` |
| F3 | `crates/studio-core/src/project_tests.rs` `joined` | duplication | copy of `report::joined` | fixed: uses `report::joined` |
| F4 | `crates/studio-app/src/report_panel.rs` `contents` | unclear structure | `Option<Option<Error>>` and a clone to show one message | fixed: one `match` |
| F5 | `crates/studio-app/src/live_panel.rs` `contents` | unclear structure | status text built every frame, also when the error label is shown instead | fixed: built only in the `else` branch |
| F6 | `crates/studio-core/src/live.rs` `short_number`; `crates/studio-app/src/checks.rs` `significant` | duplication | "round to 4 significant digits, then `format_value`" in both crates | kept: one copy needs a new public item of `studio-core` |
| F7 | `crates/studio-core/src/live.rs` `CliLiveEngine`; `report.rs` `CliReportEngine` | duplication | same engine lookup, job slots, `rest` lines, `stop`, `lines`, `poll` | kept: `report.rs` locked by 035 |
| F8 | `crates/studio-core/src/{progress,report}.rs` | naming | two different `read_lines` functions | kept: `report.rs` locked by 035 |
| F9 | `crates/studio-core/src/compat.rs` `engine_status` | dead code | `supported` set in the `Incompatible` arm, then replaced by `with_supported` | kept: locked by 009 |
| F10 | `crates/studio-core/tests/run.rs` `run_after_finish` | bug (test) | asserts `Running` after a second start of `ok`; the fake can end before the first `poll` (seen by 005) | new ticket 043 |
| F11 | `crates/studio-app/src/live_panel.rs` `contents` | bug | disabled "Start Monte Carlo" always says `Select a case first`, also while running or with a blocked engine | new ticket 044 |
| F12 | `crates/studio-core/tests/*.rs` | duplication | `Folder`, `fake_runner`, `wait_end` per test file (`run.rs`, `threads.rs`, `progress.rs`) | kept: test crates share no module (decision of 023, F7 and F23 of 034) |
| F13 | `crates/studio-app/src/library.rs` | dead code | 034 F8: `LibraryPanel::new`, `Default`, `open_folder` unused | kept: public API of the app crate |
| F14 | `crates/studio-app/src/library.rs` `curve_ui` | other (performance) | 034 F9: curve file read every frame | kept: a cache changes when outside edits show; no measured problem |
| F15 | `crates/studio-app/src/waveform.rs` `contents` | duplication | 034 F12: own file name code | kept: `lib.rs` locked by 009 |
| F16 | `crates/studio-core/src/library/check.rs`, `run.rs` | duplication | 034 F19: program lookup twice | kept: `run.rs` locked by 009 |
| F17 | `crates/studio-core/src/library/{part,live}.rs` | other (performance) | 034 F22: document serialised twice per frame | kept: needs a dirty flag (behaviour); no measured problem |
| F18 | `crates/studio-core/src/wave/result.rs` `unit_of` | dead code | 034 F24: exported, used only inside | kept: public API; file locked by 009 |

No duplicate test found: test names and bodies of `about.rs`, `compat.rs`,
`threads.rs`, `progress.rs`, `live.rs`, `run_report.rs`, `run.rs` compared.
`threads::old_engine` and `progress::old_engine` check different options and
codes (`STU050`, `STU040`).

## Decisions and assumptions

- 2026-12-26: 009's `Affected areas` is broad (`crates/studio-core/`,
  `crates/studio-app/`). Taken as the files its branch changes plus
  `CHANGELOG.md`, as cleanup 034 did. Reason: otherwise nothing is left to
  clean, and the branch shows what 009 edits.
- 2026-12-26: no CHANGELOG entry: version impact none, and `CHANGELOG.md` is
  in locked areas (009, 036), as in 034.
- 2026-12-26: no performance change, so no benchmark. F14 and F17 stay kept.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --lib --test live --test progress --test threads --test project_tests --test report` | 17, 18, 11, 19, 24, 11 passed; 0 failed |
| `cargo test --workspace --release --locked --no-fail-fast` (`f551b29`) | 39 binaries: 519 passed, 0 failed, 10 ignored; `waveform_redraw_wall_time ... ok` |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

## Test changes

None.

## Open problems

None.
