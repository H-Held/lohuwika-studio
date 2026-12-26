# 032 - Summary

## Result

- R1: job `engine` in `.github/workflows/rust.yml` (Linux): checks out
  `H-Held/lohuwika` `dev`, builds `lohuwika` and `lohuwika-libcheck` (release,
  `--locked`), sets `LOHUWIKA_REPO` and `LOHUWIKA_BIN`, runs
  `cargo test -p studio-core --tests -- --ignored --skip needs_real_programs`.
  Passes only if passed tests = `#[ignore]` lines in `crates/studio-core/tests`
  without `probe.rs` (today 7: the 5 of R1 plus `report.rs` and `threads.rs`).
- R2: Linux `Test` step runs with `--show-output` into a log; step "No silent
  skips (Linux)" runs new `scripts/check-skips.sh` on it: `silent skip in CI:
  <test>` per skip line; also fails without any `test result:` line.
- R3: `docs/TESTING.md` sections "Real engine in CI", "No silent skips in CI".
- Green: run 51868811317 (all 5 jobs, 5 of 5, before the dev merge with
  studio#006/#021). Runs 51873851939 and 51880304567 (3803132) on the final workflow: engine job
  (`passed with the real engine: 7 of 7`), Linux, macOS, deny green; Windows
  red by studio#021 (`report.rs`, also red on `dev` 529aaa8, run 51873489572),
  bug ticket studio#035.

## Decisions

- 2026-12-25: skip check as script, not inline YAML: testable locally. Small
  deviation from `Affected areas` (`scripts/check-skips.sh`, `CHANGELOG.md`).
- 2026-12-25: first engine run red: `needs_engine_report_1_1` pinned report
  `"1.1"`, LoHuWiKa `dev` writes 1.4. Test bug; own ticket studio#033
  (TC-033-1), merged first, because 032 says "No test change".
- 2026-12-26: dev brought new `#[ignore]` tests (studio#006, #007, #021) and
  new skipping tests (`threads.rs` core and app). R1/R2 named fixed files.
  Same goal, better result: engine job runs all ignored core tests with an
  automatic count; skip check reads the whole Linux test run. No second test
  run on Linux. `probe.rs` `needs_real_programs` stays out (needs
  lohuwika-emu).
- 2026-12-26: merged with Windows red. Reason: not caused here (same 2 tests
  red on `dev`), all 032 checks pass; studio#035 created and marked "fix first".
- Created: studio#033 (merged), studio#034 (overdue cleanup), studio#035.

## Rejected approaches

- Fixed count 5 in the job: broke at the next dev merge (7 tests now).
- Separate test run with `--show-output` of 4 files: misses new skip tests.

## Tests

| Check | Run or command | Result |
|---|---|---|
| C1 pos | run 51873851939, job `engine` | 7 tests `... ok`, `7 of 7` (earlier 51868811317: `5 of 5`) |
| C1 edge | run 51856544413 (before 033) | job red, `left: "1.4"`, `right: "1.1"` |
| C2 neg | temp branch, repository `H-Held/lohuwika-wrong-path` (runs 51861434806, 51873908323) | checkout `failure`, build and test `skipped` |
| C3 pos | run 51873851939, `Test (ubuntu-24.04)` | "No silent skips (Linux)" success |
| C4 neg | temp branch, Test step `sudo -E env "PATH=$PATH" cargo test ...` (run 51873913814; old form 51861440073) | tests green as root, step fails: 7 lines `silent skip in CI: ...` |
| C5 pos | `docs/TESTING.md` | both sections present |
| C6 neg | relative link check; copy with `WORKFLOW-missing.md#tests` | `links ok`; copy: `broken link: WORKFLOW-missing.md#tests`, exit 1 |
| R1 neg local | engine command with extra `--skip needs_engine_threads` | `6 of 7`, exit 1 |
| R2 local | core `threads` binary as root (`unshare -r`) / normal user | exit 1 `silent skip in CI: rejects_invalid_read_only_file` / exit 0; empty log: exit 1 `no test result in the log: no test ran` |
| full | `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, `flock ... cargo test --workspace --release --locked -j 4` (all time classes) on 3803132 (dev c182236 with cleanup 034 merged), engine command | fmt ok, clippy ok, `advisories ok, bans ok, licenses ok, sources ok`; 36 binaries, 453 passed, 0 failed, 8 ignored, exit 0; `engine passed 7 of 7`. Earlier states: 30/361, 33/400 binaries/passed, all green |

Temp branches `ticket/032-ci-real-engine--neg-engine` and `--neg-root` deleted
after the runs; run logs stay on GitHub.

## Test changes

None here. TC-033-1 in studio#033.

## Open points

- `probe.rs` `needs_real_programs` (studio#007) needs lohuwika-emu too: not in
  CI. Follow-up: build lohuwika-emu `dev` in the job.
- Engine job builds LoHuWiKa on every push (no cache).

## Version impact

none

Last complete PROGRESS.md: 186ee59.
