# 024 - Progress

Updated: 2026-12-14 UTC

## State

Review done (step 1). Base commit: `fbbf874` (`dev` at lock time).
Next: refactor only the findings marked `fixed` below.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `crates/studio-core/src/{project,import,recent,settings,run}.rs` | duplication | `Error::CannotWrite` from an `io::Error` built in 5 places (2 fns, 2 closures, 1 inline) | fixed: one `Error::cannot_write` |
| F2 | `crates/studio-core/src/{recent,settings}.rs` | duplication | `save`: same "make folder, write TOML table" code; `recent_file`/`settings_file` same path code | fixed: `write_config`, `config_file` in `recent.rs` |
| F3 | `crates/studio-core/src/run.rs` | duplication | `find_engine` builds `mspice.exe` itself; `library::exe_name` does the same | fixed: uses `exe_name` |
| F4 | `crates/studio-core/src/library/mod.rs` | naming | `find_installed_library` uses literal `"mspice"`, not `ENGINE_PROGRAM` | fixed |
| F5 | `crates/studio-core/src/library/check.rs` | duplication | `MSPICE_BIN_ENV` and `ENGINE_ENV`: two public constants, same value `MSPICE_BIN` | fixed: `MSPICE_BIN_ENV = ENGINE_ENV` (both names stay, public API) |
| F6 | `crates/studio-core/src/{project,run}.rs` | duplication | seconds since 1970 computed twice (`today_utc`, `now_seconds`) | fixed: one `now_seconds` in `project.rs` |
| F7 | `crates/studio-core/src/import.rs` | naming | literal `"library.toml"` in name checks; constant `LIBRARY_MANIFEST` exists | fixed (error text unchanged) |
| F8 | `crates/studio-core/src/library/{live,import}.rs` | duplication | same "plain relative path" check for curve files in two places | fixed: `is_plain_relative` in `library/mod.rs` |
| F9 | `crates/studio-core/src/library/live.rs` | duplication | `run_job`: same error closure written twice | fixed |
| F10 | `crates/studio-app/src/library.rs` | duplication | `colored_label(error_fg_color, error_line(..))` 5 times; `lib.rs` has `error_label` | fixed: `error_label` `pub(crate)` |
| F11 | `crates/studio-app/src/lib.rs` | naming | project tree compares folder with literal `"kicad"` | fixed: `ImportButton::Kicad.folder()` |
| F12 | `crates/studio-app/tests/gui.rs` | duplication | same "App + harness + first run" code in 4 places | kept: only 2 shared lines per place, `App::new` arguments differ; a helper saves almost nothing |
| F13 | `crates/studio-app/src/{main,lib}.rs` | duplication | settings file read twice at start (main for the runner, `App::new` for the dialog) | kept: fix needs a new `App::new` signature (public API of the app crate) |
| F14 | `crates/studio-app/src/lib.rs`, `library.rs` | bug | `mspice_path` setting never reaches the library panel: `set_mspice_path` is never called (018 open point lost in the 004 merge), `find_installed_library(None, ..)`; libcheck only found by `MSPICE_BIN`/`PATH` | new ticket 025 |
| F15 | `crates/studio-app/src/lib.rs` | bug | open or create another project while one is open: selected case of the old project stays, Run enabled, runs the old case into the new project's `results/`; a running run goes on and its state shows in the new project. Only "Close project" stops and clears | new ticket 026 |
| F16 | `crates/studio-core/src/error.rs` | unclear structure | enum variants not in code order (STU180-188 between STU004 and STU010) | kept: pure move; open feature branches (005-022) add variants here, merge conflicts |
| F17 | `crates/studio-app/src/lib.rs` | other (performance) | `cases()`/`results()` read the disk every frame (10/s while running) | kept: caching changes when new files appear (behaviour); no measured problem |
| F18 | `crates/studio-core/src/library/part.rs` | other (performance) | `is_modified` serialises the whole document, 2 times per frame | kept: part files are small; change needs a benchmark first |
| F19 | `crates/studio-core/src/workspace.rs` | other | `import` checks `can_import()` and then `let Some(project)` again | kept: second check is needed for the borrow, first also checks quit |
| F20 | `crates/studio-core/src/kicad_sexpr.rs` | other | backslash before a raw line end in a string skips the line count | kept: only line numbers in error texts; KiCad writes `\n` escapes, never raw breaks after `\` |
| F21 | `crates/studio-app/tests/gui.rs` `buttons_disabled_without_project_core_error`, `crates/studio-core/tests/workspace.rs` `import_results_accumulate_and_clear_on_close` | duplicate test | both check `STU024` text | kept: not the same check; gui test: no project ever and chooser not asked; core test: after close |
| F22 | `crates/*/tests/*.rs` | duplication | `FakeDialog`, `write`, `library`, part texts, `exe` repeated per test file | kept: test crates share no module (decision of 023); new shared module = more change than gain |
| F23 | `scripts/package.sh`, `scripts/package.ps1` | duplication | same steps twice | kept: two shells, no shared language |

## Decisions and assumptions

- 2026-12-14: `docs/reviews/2026-12-14-024-cleanup.md` written (AGENTS.md, Henry's orders 2026-12-11). No performance change, so no benchmark.
- 2026-12-14: new tickets 025, 026: next free numbers (`dev` has 005-024, archive 001-004, 016-018, 023).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
