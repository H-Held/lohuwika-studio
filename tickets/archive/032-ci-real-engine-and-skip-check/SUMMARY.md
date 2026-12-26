# 032 - Summary

## Result

- R1: job `engine` in `.github/workflows/rust.yml`: checks out `H-Held/lohuwika`
  `dev`, builds `lohuwika` and `lohuwika-libcheck` (release, `--locked`), sets
  `LOHUWIKA_REPO` and `LOHUWIKA_BIN`, runs the 5 `#[ignore]` tests with
  `-- --ignored`, fails unless exactly 5 passed.
- R2: Linux `test` job step "Test (no silent skips, Linux)": core `import`,
  `project`, `library` and app `library` with `--show-output`, log checked by new
  `scripts/check-skips.sh` (`silent skip in CI: <test>`; also fails without any
  `test result:` line).
- R3: `docs/TESTING.md` sections "Real engine in CI", "No silent skips in CI".
- Green runs: https://github.com/H-Held/lohuwika-studio/actions/runs/51863153165
  and, after merge of `dev` with studio#007,
  https://github.com/H-Held/lohuwika-studio/actions/runs/51868811317 (all 5
  jobs, `passed with the real engine: 5 of 5`).

## Decisions

- 2026-12-25: skip check as script, not inline YAML: testable locally. Small
  deviation from `Affected areas` (`scripts/check-skips.sh`, `CHANGELOG.md`).
- 2026-12-25: engine job counts passed tests (must be 5): a filter mistake must
  not give a green job with 0 tests. A new ignored engine test needs the new
  number.
- 2026-12-25: first engine run was red: `needs_engine_report_1_1` pinned report
  `"1.1"`, LoHuWiKa `dev` writes 1.4 (LoHuWiKa#177). Fault in the studio test
  (MINOR adds fields). Own ticket studio#033 (TC-033-1), merged first, because
  032 says "No test change".
- 2026-12-25: overdue cleanup ticket studio#034 created at the merge of 033.

## Rejected approaches

- Run the skip check on every OS: skips exist only on Unix as root; Linux is
  the CI case named in R2.

## Tests

| Check | Command or run | Result |
|---|---|---|
| C1 pos | CI run 51863153165, job `engine` | 5 tests `... ok`, `passed with the real engine: 5 of 5` |
| C1 before 033 | CI run 51856544413 | job red, `left: "1.4"`, `right: "1.1"` (edge case: engine breaks a test, job red) |
| C2 neg | temp branch `--neg-engine`, repository `H-Held/lohuwika-wrong-path` (run 51861434806) | checkout `failure`, build and test steps `skipped` |
| C3 pos | CI run 51863153165, Linux test job | step "Test (no silent skips, Linux)" success |
| C4 neg | temp branch `--neg-root`, `sudo -E env "PATH=$PATH" cargo test ...` (run 51861440073) | tests green, step fails: 5 lines `silent skip in CI: ...` |
| C5 pos | `docs/TESTING.md` | both sections present |
| C6 neg | relative link check of `docs/TESTING.md`; copy with `WORKFLOW-missing.md#tests` | `links ok`; copy: `broken link: WORKFLOW-missing.md#tests`, exit 1 |
| R2 local | 3 core test binaries as root in a user namespace (`unshare -r`) | exit 1, 4 skip lines; as normal user exit 0 |
| R2 local | empty log | exit 1, `no test result in the log: no test ran` |
| R1 local | engine job command, LoHuWiKa `dev` 2300731c, after merge of 033 | 5 passed; log without one result: `passed 4 of 5`, exit 1 |
| full | `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, `flock ... cargo test --workspace --release --locked -j 4` (all time classes) | dev 0f2ec69 merged: 30 binaries, 361 passed, 0 failed, 5 ignored. Again after merge of dev 6bc7c2a (studio#007): fmt, clippy ok, `advisories ok, bans ok, licenses ok, sources ok`, 33 binaries, 400 passed, 0 failed, 6 ignored; engine command 5 of 5; skip check exit 0 |

Temp branches `ticket/032-ci-real-engine--neg-engine` and `--neg-root` deleted
after the runs; the run logs stay on GitHub.

## Test changes

None here. TC-033-1 in studio#033.

## Open points

- studio#007 (merged 2026-12-26, during this ticket) added a 6th `#[ignore]`
  test in `studio-core`: `probe.rs` `needs_real_programs`. It needs
  `LOHUWIKA_EMU_BIN` too, so it is not in the job (R1 names 5 tests). Candidate
  for a follow-up ticket (build lohuwika-emu `dev` in the job).
- Engine job runs on every push and takes the engine build time (no cache).
  Cache with `actions/cache` possible later (new action, pinned SHA).

## Version impact

none

Last complete PROGRESS.md: 186ee59.
