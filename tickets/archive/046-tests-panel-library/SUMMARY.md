# 046 - Summary

- Result: done. The Tests panel passes the part libraries to `lohuwika test` as `--library <dir>`
  (repeatable option of LoHuWiKa `docs/api/test.md`). Projects with `[[devices]]` (LoHuWiKa#335)
  run instead of failing with E1516.
- Code: `TestRequest::libraries`, `test_args`, `TestEngine::libraries` (default none;
  `CliTestEngine` uses `project_libraries_with`, the lookup of studio#020 with its own setting,
  `LOHUWIKA_BIN` and `PATH`). `fake-engine test` takes `--library` and `fake_needs_library`.
- Merged into: dev. Version impact: Z.
- Last complete progress: commit bf9ab47 (`tickets/046-tests-panel-library/PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | one lookup `project_libraries_with` for the stimulus editor and the tests (R1) | the ticket asks for one shared lookup |
| 2026-12-26 | `--library` whenever a library is found, also without devices (R2) | a netlist can use library parts without `[[devices]]`; real engine: same verdict, byte-identical CSV for `rc.lohuwika.toml` with and without it |
| 2026-12-26 | no library found: no `--library`; the engine's E1516 line shows in the row (R3) | existing engine-error handling |
| 2026-12-26 | lookup in the engine trait, not in the session | the engine holds the setting and the env values; test fakes give none, so tests stay independent of the machine |

## Tests

| Command | Result (summary line) |
|---|---|
| `scripts/full-test.sh` (after merge of `dev`, e348848) | `full run: ok`; test.log 559 passed, 0 failed, 13 ignored; slow.log 1 passed |
| `cargo test --release -p studio-core --test project_tests` | 22 passed; 0 failed; 2 ignored |
| `project_library_is_passed_to_test` with the old empty library list | FAILED (row `Error`): fails before, passes after |
| `LOHUWIKA_BIN=... LOHUWIKA_REPO=... cargo test --release --locked -p studio-core --tests -- --ignored --skip needs_real_programs` (LoHuWiKa dev a80c5cf) | 12 passed, 0 failed (incl. `needs_engine_devices_test_passes`, `needs_engine_test_verdicts`) |
| GitHub Actions run 51925893334 on e348848 | all jobs green (ubuntu, windows, macos, real engine, licences) |

New tests: `project_library_is_passed_to_test` (R1, positive), `missing_library_shows_engine_error`
(R3, negative), `args_with_libraries` (R1, R2), `needs_engine_devices_test_passes` (ignored, real
engine). The first CI run (51920512216, before the merge of `dev`) had Windows red in
`progress::progress_rate` (`slowest frame 245.3555ms`, limit 50 ms), a timing test outside this
change; the run after the merge is green.

## Test changes

None. `args_of_one_test` got `libraries: Vec::new()` in its request literal (new struct field);
its expected arguments are unchanged.

## Open points

- `progress::progress_rate` (studio#005) checks frame time < 50 ms and failed once on the Windows
  runner (245 ms). Possible flaky timing test; a ticket may be needed if it repeats.
