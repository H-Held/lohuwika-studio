# 024 - Summary

- Result: done. 24 findings: 11 fixed, 3 as new tickets (025, 026, 027),
  10 kept with reason. Refactor only, no behaviour change: same GUI texts,
  error codes and messages; no test file changed.
- Base commit: `fbbf874` (`dev` at lock time).
- Merged into: `dev` (by the caller)
- Version impact: none
- Last complete progress: commit `4717541`,
  `tickets/024-cleanup/PROGRESS.md`
- Report: [docs/reviews/2026-12-14-024-cleanup.md](../../docs/reviews/2026-12-14-024-cleanup.md)

## Findings


| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `crates/studio-core/src/{project,import,recent,settings,run}.rs` | duplication | `Error::CannotWrite` from an `io::Error` built in 5 places (2 fns, 2 closures, 1 inline) | fixed: one `Error::cannot_write` |
| F2 | `crates/studio-core/src/{recent,settings}.rs` | duplication | `save`: same "make folder, write TOML table" code; `recent_file`/`settings_file` same path code | fixed: `write_config`, `config_file` in `recent.rs` |
| F3 | `crates/studio-core/src/run.rs` | duplication | `find_engine` builds `lohuwika.exe` itself; `library::exe_name` does the same | fixed: uses `exe_name` |
| F4 | `crates/studio-core/src/library/mod.rs` | naming | `find_installed_library` uses literal `"lohuwika"`, not `ENGINE_PROGRAM` | fixed |
| F5 | `crates/studio-core/src/library/check.rs` | duplication | `LOHUWIKA_BIN_ENV` and `ENGINE_ENV`: two public constants, same value `LOHUWIKA_BIN` | fixed: `LOHUWIKA_BIN_ENV = ENGINE_ENV` (both names stay, public API) |
| F6 | `crates/studio-core/src/{project,run}.rs` | duplication | seconds since 1970 computed twice (`today_utc`, `now_seconds`) | fixed: one `now_seconds` in `project.rs` |
| F7 | `crates/studio-core/src/import.rs` | naming | literal `"library.toml"` in name checks; constant `LIBRARY_MANIFEST` exists | fixed (error text unchanged) |
| F8 | `crates/studio-core/src/library/{live,import}.rs` | duplication | same "plain relative path" check for curve files in two places | fixed: `is_plain_relative` in `library/mod.rs` |
| F9 | `crates/studio-core/src/library/live.rs` | duplication | `run_job`: same error closure written twice | fixed |
| F10 | `crates/studio-app/src/library.rs` | duplication | `colored_label(error_fg_color, error_line(..))` 5 times; `lib.rs` has `error_label` | fixed: `error_label` `pub(crate)` |
| F11 | `crates/studio-app/src/lib.rs` | naming | project tree compares folder with literal `"kicad"` | fixed: `ImportButton::Kicad.folder()` |
| F12 | `crates/studio-app/tests/gui.rs` | duplication | same "App + harness + first run" code in 4 places | kept: only 2 shared lines per place, `App::new` arguments differ; a helper saves almost nothing |
| F13 | `crates/studio-app/src/{main,lib}.rs` | duplication | settings file read twice at start (main for the runner, `App::new` for the dialog) | kept: fix needs a new `App::new` signature (public API of the app crate) |
| F14 | `crates/studio-app/src/lib.rs`, `library.rs` | bug | `lohuwika_path` setting never reaches the library panel: `set_lohuwika_path` is never called (018 open point lost in the 004 merge), `find_installed_library(None, ..)`; libcheck only found by `LOHUWIKA_BIN`/`PATH` | new ticket 025 |
| F15 | `crates/studio-app/src/lib.rs` | bug | open or create another project while one is open: selected case of the old project stays, Run enabled, runs the old case into the new project's `results/`; a running run goes on and its state shows in the new project. Only "Close project" stops and clears | new ticket 026 |
| F16 | `crates/studio-core/src/error.rs` | unclear structure | enum variants not in code order (STU180-188 between STU004 and STU010) | kept: pure move; open feature branches (005-022) add variants here, merge conflicts |
| F17 | `crates/studio-app/src/lib.rs` | other (performance) | `cases()`/`results()` read the disk every frame (10/s while running) | kept: caching changes when new files appear (behaviour); no measured problem |
| F18 | `crates/studio-core/src/library/part.rs` | other (performance) | `is_modified` serialises the whole document, 2 times per frame | kept: part files are small; change needs a benchmark first |
| F19 | `crates/studio-core/src/workspace.rs` | other | `import` checks `can_import()` and then `let Some(project)` again | kept: second check is needed for the borrow, first also checks quit |
| F20 | `crates/studio-core/src/kicad_sexpr.rs` | other | backslash before a raw line end in a string skips the line count | kept: only line numbers in error texts; KiCad writes `\n` escapes, never raw breaks after `\` |
| F21 | `crates/studio-app/tests/gui.rs` `buttons_disabled_without_project_core_error`, `crates/studio-core/tests/workspace.rs` `import_results_accumulate_and_clear_on_close` | duplicate test | both check `STU024` text | kept: not the same check; gui test: no project ever and chooser not asked; core test: after close |
| F22 | `crates/*/tests/*.rs` | duplication | `FakeDialog`, `write`, `library`, part texts, `exe` repeated per test file | kept: test crates share no module (decision of 023); new shared module = more change than gain |
| F23 | `scripts/package.sh`, `scripts/package.ps1` | duplication | same steps twice | kept: two shells, no shared language |
| F24 | `crates/studio-app/tests/library.rs` `part_editor_saves_with_backup` | bug (flaky test) | failed once in a full run (`No nodes found` for "Saved" after one `harness.run()`); passed 51 other runs, also under CPU load; code path not changed by 024 | new ticket 027 |


New bug tickets: [025](../025-library-lohuwika-path/rd.md) Library panel
ignores the lohuwika_path setting; [026](../026-run-on-project-change/rd.md)
Run panel keeps the old project's case after opening another project;
[027](../027-flaky-part-save-test/rd.md) GUI test
part_editor_saves_with_backup failed once.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Report `docs/reviews/2026-12-14-024-cleanup.md` | AGENTS.md, Henry's orders 2026-12-11 |
| 2026-12-14 | No performance change, no benchmark | F17, F18 change behaviour or need a benchmark first; kept |
| 2026-12-14 | New tickets 025, 026, 027 | next free numbers (`dev` 005-024, archive 001-004, 016-018, 023) |
| 2026-12-14 | No CHANGELOG entry | version impact none, users see no difference |

## Rejected approaches

- Reordering `Error` variants by code (F16): merge conflicts with open feature branches.
- Test helper module shared by test files (F22): decision of 023 stands.

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: table above, every finding with file, kind, result |
| C2 | pass: changed code files = F1-F11 files; other changed files: ticket files 024-027 and `docs/reviews/2026-12-14-024-cleanup.md` |
| C3 | pass: see Tests |
| C4 | pass: all negative tests of 002, 003, 004, 016, 018, 023 unchanged and passing; 165 passed on base and on branch |
| C5 | pass: refactor only; bugs F14, F15, F24 link tickets 025, 026, 027, not fixed |
| C6 | pass: no test merged or removed, no `Test-Change` trailer needed |
| C7 | pass: `git diff fbbf874 -- 'crates/*/tests'` empty |
| C8 | pass: only lock on `dev` is 024; no overlap |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (base `fbbf874`, Linux, Rust 1.97.0) | 165 passed, 0 failed, 2 ignored |
| `cargo test --workspace --release --locked` (branch, Linux, Rust 1.97.0) | 165 passed, 0 failed, 2 ignored (one earlier branch run: 1 failed, F24 / ticket 027; one run with stale test binaries of the base worktree, see Open points) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100.1, Docker `rust:1.100`) | clean, exit 0 |
| `cargo fmt --check` (Rust 1.97.0 and 1.100.1) | clean |
| `cargo deny --locked check` (0.22.2) | `advisories ok, bans ok, licenses ok, sources ok` |

## Test changes

None.

## Open points

- Base run used a second worktree with the same `target/`; afterwards
  `package.rs` test binaries kept the removed worktree path
  (`env!("CARGO_MANIFEST_DIR")`) and failed with `NotFound`.
  `cargo clean --release -p lohuwika-studio -p studio-core` fixed it. Tool
  effect, not a code problem.

## Files left for the next cleanup

- None skipped for locks (only 024 locked).
- Kept findings to look at again: F13 (with 025), F16 (when no feature branch
  is open), F17, F18 (with a benchmark), F22.
