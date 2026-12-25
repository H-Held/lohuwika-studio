# 032 - Progress

Updated: 2026-12-25 22:40 UTC

## State

- R1: job `engine` in `.github/workflows/rust.yml` written. Not yet run on CI.
- R2: step "Test (no silent skips, Linux)" plus `scripts/check-skips.sh`.
- R3: open.

## Next step

Local tests of `scripts/check-skips.sh` (normal user, root in a user namespace),
local run of the 5 ignored tests with an engine from LoHuWiKa `dev`, then CI.

## Decisions and assumptions

- 2026-12-25: skip check as script `scripts/check-skips.sh`, not inline YAML.
  Reason: testable locally with positive and negative logs. Small deviation from
  `Affected areas`.
- 2026-12-25: engine job checks that exactly 5 tests passed. Reason: a filter
  mistake must not give a green job with 0 tests.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
