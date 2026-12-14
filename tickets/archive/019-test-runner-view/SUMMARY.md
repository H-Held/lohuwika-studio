# 019 - Summary

- Result: done, against the real `lohuwika test` (LoHuWiKa#141, spec
  `docs/api/test.md` in LoHuWiKa, on LoHuWiKa `dev` since 2026-12-14).
  "Tests" panel (menu bar button, left): `[[tests]]` of
  `<name>.lohuwika.toml` (old `.mspice.toml` found), Run all, Run selected,
  Stop tests; table `name | status | duration | failing check | value`;
  test in `error` shows the engine message; crash = row `error` with
  `exit code <n>: <error line>`, the others run; click on a failing row
  opens the waveform at the failing time with the probed signals. Errors
  `STU190` to `STU192`. Studio side: [docs/TEST_RUNNER.md](../../docs/TEST_RUNNER.md),
  links to the engine spec.
- Core: `project_tests.rs` (`project_tests`, `tests_file`,
  `project_threads`, `test_args`, `parse_test_report`, `error_line`,
  `TestEngine`, `CliTestEngine`, `TestSession`, `TestRow`, `TestStatus`);
  `run_report.rs` JSON helpers `pub(crate)`. fake-engine: `test` command as
  `docs/api/test.md` (exit 0/1/2/3, E1441, E1443, unknown option exit 2,
  `-o` only for pass/fail), behaviour per test from `fake = "..."`, argument
  log `fake_args_log`.
- App: `tests_panel.rs` (`TestsPanel`); `WaveformPanel::focus`; `lib.rs`
  field, `with_test_engine`, accessor, menu button, 2 calls in `show`,
  settings path.
- New dependencies: none.
- Merged into: dev. `origin/dev` (rename MSpice -> LoHuWiKa) merged into
  the branch first.
- Version impact: Y
- Last complete progress: no `PROGRESS.md`; code commits `b1badd2`
  (view), `1a43059` (merge of `origin/dev`), `ad61369` (adaptation to
  `docs/api/test.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | First built against an assumed CLI (`docs/TEST_RUNNER.md`) | no `lohuwika test` then; decision `2026-12-14-019-lohuwika-test-interface.md`: Henry: LoHuWiKa owns the spec (LoHuWiKa#141), 019 adapts at merge |
| 2026-12-15 | CLI `lohuwika test <file> --test <name> --json -o <csv>`, one call per test | spec allows one call for all tests, but `-o` needs exactly one `--test` (E1443) and the waveform needs a CSV per test; C4 and C6 also need it |
| 2026-12-15 | No `--threads` | engine has none yet (spec "Not yet", LoHuWiKa#008), rejects it with exit 2. `project_threads` kept (reads, not passed, documented) |
| 2026-12-15 | Stdout JSON read first, whatever the exit code | spec: exit 1 with a test in `error` still prints a valid report; row shows `message` |
| 2026-12-15 | No JSON: exit 0/3 = `STU191`; other code = `exit code <n>: <error line>`; error line skips a last `Run '... --help' for usage.` | exit 2 errors end with that usage line |
| 2026-12-15 | Project file: also old ending `.mspice.toml`; both count for "several project files" | same rule as the engine (E1303) |
| 2026-12-15 | fake `crash` always a process crash, new fake `error <message>` | real engine: a test error is in the report, a panic is not |
| 2026-12-14 | Tests in the only project file of the project folder; several = STU190 | same rule as `lohuwika report` / `lohuwika test` |
| 2026-12-14 | Studio reads only `name` and `expect[].probe` | verdicts only from LoHuWiKa (AGENTS: no engine logic) |
| 2026-12-14 | Buttons "Run all", "Run selected", "Stop tests"; heading "Project tests"; menu button "Tests" | "Stop" and "Run" already exist in the run view |
| 2026-12-14 | Panel closed by default | layouts of other GUI tests and screenshots unchanged |
| 2026-12-14 | Failing time view: cursor 1 at the reported time, view 20 % of the run around it, only probed signals on | C5 ±1 sample holds exactly |
| 2026-12-14 | Result CSV `results/test-<name>-<UTC>.csv`, kept for pass/fail, removed for error/stopped | same life as run results (studio#004) |
| 2026-12-14 | Run all reads the project file again; Run selected does not | a test removed meanwhile gives E1441 in its row |
| 2026-12-14 | Table in a vertical scroll area only | horizontal bar covered the last row |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: GUI `run_all_three_rows`; core `lists_three_tests`, `run_all_three_final` |
| C2 | pass: GUI `no_tests_text`; core `no_tests_empty` |
| C3 | pass: real engine `needs_engine_test_verdicts` (`#[ignore]`, LoHuWiKa `dev` 86fa9dd): one `lohuwika test --json` of 4 tests (pass, fail, pass, error E1442; exit 1) equals Studio per test; failing time 0.002 s from the real CSV. Fake: `verdicts_equal_cli_json` |
| C4 | pass: core `crash_on_test_2_others_finish`; GUI `crash_on_test_2`; also `error_test_exit_1_reads_json`, `exit_2_shows_error_line`, GUI `error_test_shows_message` |
| C5 | pass: GUI `click_failing_row_opens_waveform` |
| C6 | pass: core `stop_within_3_s_no_orphan`, `drop_ends_process`; GUI `stop_during_run`, `close_project_stops_tests` |
| C7 | deferred: `lohuwika test` has no `--threads` (LoHuWiKa#008). Limit read, not passed, tests run: core `project_limit_read_not_passed`, GUI `project_limit_two` |
| C8 | pass: core `no_limit_no_threads_argument`; GUI `no_project_limit` |
| C9 | pass: GUI `click_passing_row_only_selects` |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked` | 351 passed, 0 failed, 4 ignored |
| `LOHUWIKA_BIN=<LoHuWiKa dev 86fa9dd> ... --test project_tests -- --ignored` | 1 passed |
| clippy (Docker rust:1.100), fmt, cargo deny | clean / ok |

## Test changes

Old tests outside 019 unchanged. 019's own tests changed for the real
interface (C7 test, `args_of_one_test` without `--threads`, C3 fake uses
`error`).

## Open points

- C7: pass `--threads` when LoHuWiKa#008 adds it to `lohuwika test`;
  studio#006 merge replaces `project_threads` with its setting.
- Screenshot by eye not done.
