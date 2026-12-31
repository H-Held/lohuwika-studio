# 040 - Summary

## Result

The local full run gives the CI verdict: `scripts/full-test.sh` (documented
in `docs/TESTING.md`, "Full run").

1. all tests except `speed_slow`, in parallel (CI step "Test")
2. the `speed_slow` tests alone, `--test-threads=1` (CI step "Test (wall
   time, alone)")
3. `scripts/check-skips.sh --list`: no silent skip, and every test of
   `cargo test -- --list` has a result line; else
   `missing test in full run: <test>`

Any red step makes the run red (`full run: FAILED`). No retry; the 16 ms
limit, the time class and the test code are unchanged. Both test steps use
`--no-fail-fast`, so one red binary does not hide the others.

## Decisions

- 2026-12-26: step 2 filters `speed_slow`, not the wall-time test by name.
  Step 1 skips the same filter, so a new `speed_slow` test cannot fall
  between the steps; it runs alone too.
- 2026-12-26: R2 check in `scripts/check-skips.sh` (the 032 skip check) as
  new option `--list <file>`. Names are counted (same name in two binaries
  needs two result lines); `ignored` counts as a result. Without `--list`
  the script works as before, so CI (protected `.github/`) is unchanged.
- 2026-12-26: as root the script fails on skip lines like CI (R1: same
  verdict as CI). `cargo test` alone still allows the skip locally.
- 2026-12-26: `AGENTS.md` (protected) still says "All tests: `cargo test
  --workspace --release --locked`". Question to Henry:
  `decisions/closed/2026-12-26-040-agents-full-run-command.md`. Blocks nothing.

## Rejected approaches

- Retry of the wall-time test on failure: hides real slowdowns (ticket edge
  case).
- Changing the CI workflow: protected and not needed; CI already runs the
  test alone.

## Tests

| Check | Command | Result |
|---|---|---|
| C1 pos | `flock ... FULL_TEST_LOGS=<dir> scripts/full-test.sh -j 4` on 01e3bd4, with `cargo build -j 4 --release --workspace --locked` of another worktree started at the same time (04:13:22 to 04:24:36 UTC; the run ended 04:25:24, so the build overlapped step 1, not step 2) | `full run: ok`; step 1: 36 binaries, 452 passed, 0 failed, 8 ignored; step 2: `waveform::speed_slow::waveform_redraw_wall_time ... ok`, median 4.558 ms, alone (`1 passed; 66 filtered out`); list 461 = 452 + 8 + 1 |
| C2 neg | same, with `std::thread::sleep(20 ms)` at the start of `WaveformPanel::show` (local only, reverted) | `full run: FAILED`; step 1 green (452 passed, CPU-time test unaffected by sleep); step 2 `FAILED`, median 31.134 ms |
| C3 neg | `scripts/check-skips.sh --list list.log test.log` (C1 logs, without step 2) | `missing test in full run: waveform::speed_slow::waveform_redraw_wall_time`, exit 1; with `slow.log` exit 0 |
| script | `check-skips.sh --list` on hand-made logs: missing name, doubled name, ignored with reason, doc test name | missing reported, exit 1; complete, exit 0; without `--list` unchanged |
| req | `cargo test --release --locked -p lohuwika-studio --test gui -- speed_slow::waveform_redraw_wall_time --test-threads=1` | part of step 2, `ok. 1 passed` |
| full | `flock ... scripts/full-test.sh -j 4` on 7d36a90 (dev 2ef3317 and studio#035 merged; later only `tickets/` changed) | `full run: ok`; step 1: 39 binaries, 518 passed, 0 failed, 10 ignored; step 2: wall time median 9.736 ms, `ok. 1 passed; 73 filtered out`; list 529 = 518 + 10 + 1 |
| lint | `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |

## Test changes

None. No test, limit or time class changed.

## Open points

None. Decision `2026-12-26-040-agents-full-run-command`: A (Henry, 2026-12-30), `AGENTS.md` names
`scripts/full-test.sh` since then.

## Version impact

none (scripts and docs).

## Last complete PROGRESS.md

Commit 2d00f85.
