# 063 - Summary

## Result

"Start live" reads a changed netlist again: a slider that was not moved takes the new value and limits, a moved one keeps its own, a slider without its element goes. Before, the run used the new value and the slider showed the old one. Docs: `docs/LIVE_EDIT.md`. Version impact: Z.

## Tests

| Check | Test |
|---|---|
| C1, C5 | `studio-app/tests/live_edit.rs` `start_reads_a_changed_netlist`; `studio-core/tests/live_edit.rs` `slider_without_its_element_goes` |
| C2, C3, C4 | `studio-core/tests/live_edit.rs` `sliders_follow_a_changed_netlist` |
| C6 | `studio-app/tests/live_edit.rs` `unreadable_netlist_keeps_the_sliders` |

| Command | Result |
|---|---|
| the new test on the old code | failed as described in `rd.md` |
| `scripts/full-test.sh -j 5` at `25350876` (Linux, local) | 729 passed, 0 failed, 18 ignored |
| 7 planted faults | all found |
| clippy, fmt, `cargo deny check` | ok |
| CI at `25350876` | run 52974511660: all jobs green (Linux, Windows, macOS, real engine, licences) |

## Test changes

None.

## Open points

- Not tried by hand in a window. Merged together with 064.
- Last complete progress: commit `25350876`.
