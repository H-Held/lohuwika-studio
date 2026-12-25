# 032 - Progress

Updated: 2026-12-25 23:05 UTC

## State

- R1: job `engine` in `.github/workflows/rust.yml` written. Not yet run on CI.
- R2: step "Test (no silent skips, Linux)" plus `scripts/check-skips.sh`.
- R3: `docs/TESTING.md` sections "Real engine in CI", "No silent skips in CI".
- Local engine run (LoHuWiKa `dev` 2300731c): 4 of 5 pass.
  `needs_engine_report_1_1` fails: `left: "1.4"`, `right: "1.1"`. The engine
  writes report 1.4 since LoHuWiKa#177 (TC-177-1); Studio reads it correctly,
  measurement names and times equal `ramp.json`. Bug in the studio test (pins
  the exact MINOR). Fix: studio#033 (test change, own ticket, because 032 has
  "No test change").

## Next step

Fix studio#033, merge it, merge `dev` here, then push and check CI (C1 to C4).

## Decisions and assumptions

- 2026-12-25: skip check as script `scripts/check-skips.sh`, not inline YAML.
  Reason: testable locally with positive and negative logs. Small deviation from
  `Affected areas`.
- 2026-12-25: engine job checks that exactly 5 tests passed. Reason: a filter
  mistake must not give a green job with 0 tests.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test import --test project --test library -- --show-output`, `-p lohuwika-studio --test library`, then `scripts/check-skips.sh` (normal user) | 21, 34 (1 ignored), 17, 19 passed; check exit 0 |
| same 3 core test binaries as root in a user namespace (`unshare -r`), then `scripts/check-skips.sh` | tests pass; check exit 1, 4 lines `silent skip in CI: ...` (`target_not_writable_gives_stu014_and_source_untouched`, `save_errors_on_read_only_file_and_keeps_changes`, `readonly_parent_leaves_nothing`, `readonly_parent_removes_only_own_folders`) |
| empty input to `scripts/check-skips.sh` | exit 1, `no test result in the log: no test ran` |
| engine job command, `LOHUWIKA_REPO`/`LOHUWIKA_BIN` = LoHuWiKa `dev` 2300731c | 4 passed, 1 failed (`needs_engine_report_1_1`), `passed 3 of 5` counted (exit 101 stops the job first) |

## Test changes

None.

## Open problems

None.
