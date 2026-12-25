# 032 - CI job with the real engine and check for silent skips

- Status: in-progress
- Difficulty: medium (CI, engine build from other repo, output check)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1 (Claude Code)
- Base: dev
- Branch: ticket/032-ci-real-engine
- Merge into: dev
- Needs: none
- Related: LoHuWiKa#215
- Decision: Henry, 2026-12-21 (`.github/` change, test rebuild plan 7.4)
- Version impact: none

## Goal

No studio test in CI talks to the real LoHuWiKa engine today. 5 tests that do
are `#[ignore]` (need `LOHUWIKA_BIN` / `LOHUWIKA_REPO`). Read-only tests skip
silently as root. Run the 5 tests in CI, and fail CI when a skip line appears.

## Requirements

- R1: New job in `.github/workflows/rust.yml` (Linux): checks out
  `H-Held/lohuwika` branch `dev`, builds `lohuwika` and `lohuwika-libcheck`
  release, sets `LOHUWIKA_BIN` and `LOHUWIKA_REPO`, runs the 5 ignored tests in
  `studio-core` (`library.rs` 1, `project_tests.rs` 1, `run.rs` 1,
  `run_report.rs` 2) with `-- --ignored`.
- R2: Linux test job runs `import.rs`, `project.rs`, `library.rs` (core and
  app) with `--show-output` and fails with `silent skip in CI: <test>` if
  output has `skipped: ` and `writable (root?)`.
- R3: `docs/TESTING.md`: job, what it needs, skip rule.

## Edge cases and errors

- Engine build fails: job fails, no silent pass.
- LoHuWiKa `dev` breaks a studio test: job red, bug ticket in the repo at fault.

## Affected areas

- `.github/workflows/rust.yml`, `docs/TESTING.md`

## Out of scope

- No test change. Skips stay for local root runs.

## Decisions and assumptions

- 2026-12-21: skip rule "CI fails on skip line" (Henry).
- 2026-12-21: engine from LoHuWiKa `dev`, not a release tag (assumed, matches emu job `emulators`).
