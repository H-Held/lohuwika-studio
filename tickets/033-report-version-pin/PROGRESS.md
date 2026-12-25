# 033 - Progress

Updated: 2026-12-25 23:20 UTC

## State

Test fixed (TC-033-1), C1 to C3 done locally. Next: full test run, merge.

## Next step

Full test run, SUMMARY.md, merge.

## Tests

| Command | Result (summary line) |
|---|---|
| `LOHUWIKA_BIN=<LoHuWiKa dev 2300731c>/target/release/lohuwika cargo test --release --locked -p studio-core --test run_report -- --ignored` | before: 1 passed, 1 failed (`left: "1.4"`, `right: "1.1"`); after: 2 passed |
| same, wrapper writes `"1.0"` | `needs_engine_report_1_1` FAILED at the MINOR check |
| same, wrapper sets `rise` time 0.0099 | FAILED, `("rise", Some(0.0099))` vs `("rise", Some(0.0015))` |

## Test changes

TC-033-1, see `docs/TEST_CHANGES.md`.
