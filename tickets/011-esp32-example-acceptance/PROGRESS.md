# 011 - Progress

- 2026-12-31: menu, project copy, firmware lookup and acceptance tests are merged into `dev` (tested commit `7d5ba8d1`). The ticket stays open.

## Checks

| Check | State |
|---|---|
| C1, C2, C10, C11 | pass: `crates/studio-core/tests/examples.rs` (10 tests), `crates/studio-app/tests/gui/examples.rs` |
| C3, C4 | pass on Linux with the real programs (LoHuWiKa `dev` 663f4e02, lohuwika-emu `dev` f9d0743): LED curve, `GPIO2` and `GPIO4`, `tick`; result and events equal to the CLI run byte for byte. By hand, not in CI |
| C5 | pass |
| C6 to C9, C13 | pass with `fake-emu` and `fake-engine` as processes. A frame takes less than 100 ms CPU time and never waits 1 s |
| C12 | pass with the real programs; the boot ROM always writes to UART0, see `rd.md` |
| Windows by hand | open, no Windows machine |
| Linux CI job with emulators (R4) | open, needs `.github/`: decision 011 |

| Command | Result |
|---|---|
| `scripts/full-test.sh -j 5` at `7d5ba8d1` (Linux, local) | 721 passed, 0 failed, 18 ignored |
| tests `needs_real*` of `gui` at `7d5ba8d1`; of `probe` at `fef7aa77` (after it only a GUI test changed) | 2 passed; 2 passed |
| 13 planted faults | all found; one only after one more test |
| clippy, fmt, `cargo deny check` | ok |
| CI at `fef7aa77`, run 52968638268 | failed on Windows and macOS: `acceptance_emu_missing_stu080` found the message twice. Reason: the test took lohuwika-emu away while Studio still read its target list. Shown with a delay of 2, 5 and 10 ms before the list: the old test fails, the new one waits for the list and passes |
| CI at `7d5ba8d1` | run 52970034353: all jobs green (Linux, Windows, macOS, real engine, licences) |

## Next

1. Decision 011: then the CI job.
2. C1 to C3 on Windows by hand, into `results.md`.

## Test changes

TC-011-1: the UART console of a run without bytes.
