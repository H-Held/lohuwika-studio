# 064 - Summary

## Result

A run without firmware no longer puts the lohuwika-emu state of an older run back over a newer "Check again". `RunControl::emu_status` is the state of the last run request. Version impact: Z.

## Tests

| Check | Test |
|---|---|
| C1 | `studio-app/tests/gui/firmware.rs` `run_without_firmware_keeps_the_emu_state` |
| C2 | `studio-core/tests/cosim.rs` `without_firmware_emu_missing_runs` (as before) |
| C3, C4 | `studio-app/tests/gui/firmware.rs` `run_with_firmware_shows_its_own_emu_state` |

| Command | Result |
|---|---|
| the new test on the old code | failed as described in `rd.md` |
| `scripts/full-test.sh -j 5` at `25350876` (Linux, local) | 729 passed, 0 failed, 18 ignored |
| 2 planted faults | all found |
| clippy, fmt, `cargo deny check` | ok |
| CI at `25350876` | run 52974511660: all jobs green (Linux, Windows, macOS, real engine, licences) |

## Test changes

None.

## Open points

- Not tried by hand in a window. Merged together with 063.
- Last complete progress: commit `25350876`.
