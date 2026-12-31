# 062 - Summary

## Result

Cleanup after 061, 041, 012, 009 and 010, with the files skipped by cleanup 060. 15 findings: 9 fixed, 2 bugs as new tickets, 4 kept with their
reason. Users see no difference. Report with all findings (file, kind, result), benchmark and skipped files:
[2026-12-31-062-cleanup.md](../../../docs/reviews/2026-12-31-062-cleanup.md). Version impact: none.

| Result | Findings |
|---|---|
| fixed | F1 to F6: engine line process, removal of result files, start of a run, first line, unreachable error, split `impl`. F7: pin rows. F8, F9: missing tests |
| new ticket | F10: [063](../../063-slider-old-netlist-value/rd.md). F11: [064](../../064-old-emu-state/rd.md) |
| kept, reason in the report | F12 to F15 |

## Tests

| Command | Result |
|---|---|
| `scripts/full-test.sh -j 5` at `a8d09194` (Linux, local) | 723 passed, 0 failed, 18 ignored |
| tests with the real LoHuWiKa and lohuwika-emu (`needs_real*`, `needs_engine_live*`) at `a8d09194` | 6 passed |
| 7 planted faults in the changed code | all found; two of them only after the two new tests |
| drawing 20 dense pin rows, median of 15 | 10.1 ms before, 6.2 ms after, same traces |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check`, `cargo deny check` | ok |
| CI at `a8d09194` | run 52972863015: all jobs green (Linux, Windows, macOS, real engine, licences) |

## Test changes

None. New: `lines_before_the_end_are_kept`, `case_firmware_setting_without_target_stu085`.

## Open points

- Next cleanup: the files of 011 (`examples.rs`, `gui/examples.rs`).
- Last complete progress: commit `a8d09194`.
