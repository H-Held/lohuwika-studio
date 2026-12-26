# 043 - Progress

Updated: 2026-12-26 09:00 UTC

## State

Base commit: `2ef3317` (`dev` at lock time). Fix, reproduction, mutation and
load checks done. Full run green on `80e6a4c` (dev merged in).

## Next step

SUMMARY, archive, merge into `dev`.

## Decisions and assumptions

- 2026-12-26: fix in the tests only, no new fake command. Reason:
  `fake-engine.rs` is changed by the locked 009; a deterministic check needs
  no gate command.
- 2026-12-26: every changed expectation is a test change (TC-043-1 to 3),
  also where only the moment of the `Running` check moves. Reason: an
  assertion is removed or replaced.

## Tests

| Command | Result (summary line) |
|---|---|
| Reproduction: old tests with a 500 ms sleep between `start` and the first `poll` (local, not committed); `cargo test --release --locked -p studio-core --no-fail-fast --test run --test progress` | `run_after_finish`, `fake_runs_ok`, `new_engine_no_error` FAILED: `left: Finished { .. }`, `right: Running` |
| Same 500 ms sleep in the new tests | run 20 passed, progress 11 passed; 0 failed |
| Mutation: second start returns `STU032` (C2) | `run_after_finish` FAILED (`unwrap` of `Err`) |
| Mutation: second run never ends | `run_after_finish` FAILED: `run did not end within 10s` |
| Mutation: `poll` gives `Idle` for a live process | `running_while_engine_runs` FAILED |
| Mutation: `RunControl::run` does not set `Running` | `new_engine_no_error` FAILED |
| C1, C3: `run` and `progress` test binaries 20 times each, `--test-threads=16`, load average 7.7 to 10 (other sessions' builds) | 20 of 20 pass |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| Full run 1: `scripts/full-test.sh -j 2` (`d104f3e`, load average 18) | FAILED: step 1 519 passed, 0 failed, 10 ignored; step 2 `waveform_redraw_wall_time` median 16.038 ms (limit 16 ms; load, studio#040) |
| Full run 2: `scripts/full-test.sh -j 2` (`80e6a4c`, load average 1 to 5.6) | `full run: ok`; step 1 41 binaries, 556 passed, 0 failed, 12 ignored; step 2 1 passed (`waveform_redraw_wall_time ... ok`) |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |

## Test changes

- TC-043-1 `run::run_after_finish`: no `Running` from the first `poll`;
  both runs end `Finished` with their own result, second CSV exact.
- TC-043-2 `run::fake_runs_ok`: the `Running` check moves to new
  `run::running_while_engine_runs` (`hang` fake, checked after its partial
  file has content, then `stop` gives `Stopped`).
- TC-043-3 `progress::new_engine_no_error`: `Running` from
  `RunControl::state()` right after `run`.
- Recorded: comments at the tests, `docs/TEST_CHANGES.md`, board "Test
  changes", commits `11a92e3`, `840ee95`, `d6d49e1` with `Test-Change`.

## Open problems

None.
