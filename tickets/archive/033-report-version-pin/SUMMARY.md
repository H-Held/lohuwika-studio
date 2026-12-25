# 033 - Summary

## Result

`needs_engine_report_1_1` (`crates/studio-core/tests/run_report.rs`, `#[ignore]`)
accepts every report 1.x from 1.1 on. It pinned `"1.1"`; LoHuWiKa `dev`
writes 1.4 since LoHuWiKa#177. Found by studio#032 (engine job red on CI run
51856544413). No product code change.

## Decisions

- 2026-12-25: fault in the studio test, not in LoHuWiKa. LoHuWiKa
  `docs/api/report.md`: the version changes when fields change; MINOR adds
  fields (TC-106-1, TC-164-1, TC-177-1). Studio `parse_report` checks MAJOR only.
- 2026-12-25: own ticket, not part of studio#032, because 032 says "No test
  change".

## Rejected approaches

- Pin `"1.4"`: breaks again at the next MINOR of LoHuWiKa.

## Tests

| Command | Result (summary line) |
|---|---|
| `LOHUWIKA_BIN=<LoHuWiKa dev 2300731c> cargo test --release --locked -p studio-core --test run_report -- --ignored` | before: 1 passed, 1 failed (`left: "1.4"`, `right: "1.1"`); after: `test result: ok. 2 passed` |
| same, wrapper engine writes `"1.0"` (C2) | `needs_engine_report_1_1` FAILED at the MINOR check (line 479) |
| same, wrapper sets the `rise` time to 0.0099 (C3) | FAILED, `("rise", Some(0.0099))` vs `("rise", Some(0.0015))` |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok; `advisories ok, bans ok, licenses ok, sources ok` |
| `flock ... cargo test --workspace --release --locked -j 4` (all time classes, after merge of `dev` 6743ddf) | 30 binaries, 361 passed, 0 failed, 5 ignored; exit 0 |

C4: TC-033-1 in test comment, `docs/TEST_CHANGES.md`, this file, board, commit
trailer. C5: `grep -c TC-033-1` on a copy of `docs/TEST_CHANGES.md` without the
row gives 0.

## Test changes

- TC-033-1: `report_version == "1.1"` becomes MAJOR 1, MINOR at least 1. Row in
  `docs/TEST_CHANGES.md`.

## Open points

None. studio#032 can now get a green engine job.

## Version impact

none

Last complete PROGRESS.md: 90b0f63.
