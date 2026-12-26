# 043 - Summary

- Result: done. `run::run_after_finish`, `run::fake_runs_ok` and
  `progress::new_engine_no_error` no longer depend on the time between
  `start` and the first `poll`. New test `run::running_while_engine_runs`
  checks `Running` while the engine is alive for sure. Product code
  unchanged (C4: no change in `crates/studio-core/src/`).
- Cause: `CliRunner::poll` uses `try_wait`. A short fake (`ok`, 100 ms,
  200 ms) can end before the first `poll`, which then gives `Finished`.
  Bug in the tests, not in `CliRunner`.
- Merged into: dev. Version impact: none (tests only).
- Last complete progress: commit `b491708`, `tickets/043-run-after-finish-race/PROGRESS.md`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | No new fake command (no gate); deterministic checks instead | `fake-engine.rs` is changed by the locked 009; none is needed |
| 2026-12-26 | All three changes are test changes TC-043-1 to TC-043-3, also where only the moment of the check moves | an assertion is removed or replaced |
| 2026-12-26 | `Running` of `CliRunner` checked with the `hang` fake after its partial file has content | the process is alive for sure then; no sleep, no retry |
| 2026-12-26 | `new_engine_no_error` reads `RunControl::state()` right after `run` | `run` sets `Running` itself; C15 of 005 checks that state |
| 2026-12-26 | Full run with `scripts/full-test.sh` (TESTING.md since 040) | binding command on `dev` |

## Rejected approaches

- Longer `sleep` in the fakes or a retry loop: only hides the race.
- Accept `Running` or `Finished` from the first `poll`: weaker check.

## Tests

| Command | Result (summary line) |
|---|---|
| Reproduction: old tests with a 500 ms sleep before the first `poll` (local) | 3 FAILED: `left: Finished { .. }`, `right: Running` |
| Same sleep in the new tests | run 20 passed, progress 11 passed; 0 failed |
| Mutations (local): second start `STU032`; second run never ends; `poll` `Idle` while alive; `run` without `Running` | each fails the matching test |
| `run` and `progress` binaries 20 times, `--test-threads=16`, load 7.7 to 10 | 20 of 20 pass |
| `scripts/full-test.sh -j 2` (`80e6a4c`) | `full run: ok`; 41 binaries, 556 passed, 0 failed, 12 ignored; slow step 1 passed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean |

A first full run (`d104f3e`, load average 18) was red only by
`waveform_redraw_wall_time` (median 16.038 ms, limit 16 ms), the
load-sensitive test of 040. Lock released, second run at low load green.
After `80e6a4c` only `tickets/` changed.

## Test changes

- TC-043-1 `run_after_finish`: both runs end `Finished` with their own
  result file; second CSV exact. No `Running` from the first `poll`.
- TC-043-2 `fake_runs_ok`: `Running` check moved to new
  `running_while_engine_runs`.
- TC-043-3 `new_engine_no_error`: `Running` from `RunControl::state()`.
- Recorded at the tests, in `docs/TEST_CHANGES.md`, on the board, and in
  commits `11a92e3`, `840ee95`, `d6d49e1` (trailer `Test-Change`).

## Open points

None.
