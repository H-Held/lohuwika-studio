# 029 - Summary

- Result: done. `speed_medium::waveform_redraw_20_signals_1e6_points`
  (008 C4) measures CPU time of the drawing thread; limit 16 ms, median of
  50 unchanged. Wall time kept as `speed_slow::waveform_redraw_wall_time`
  (16 ms, median of 50). Shared setup `redraw_times(now)`.
- Clock per OS (test-only crate `cpu-time` 1.0.0, MIT OR Apache-2.0): Linux
  and macOS `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`; Windows
  `GetThreadTimes`.
- Base commit: `8053a2b` (`dev` at lock time).
- Version impact: none (test only). CHANGELOG entry marked `(Z)`: file
  allows only X/Y/Z, like the test-only entry of studio#023.
- Last complete progress: none (one session, no `PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | New dev-dependency `cpu-time` | std has no thread CPU time; workspace has `unsafe_code = "forbid"` (no own FFI); `rustix` (present) has `ThreadCPUTime` only on Unix, Windows still needs `unsafe`. Adds `winapi` 0.3.9 + 2 `winapi-*-gnu` (Windows only, MIT OR Apache-2.0). `cargo deny check`: advisories, bans, licenses, sources ok |
| 2026-12-14 | Windows: mean of the 50 frames also < 16 ms | `GetThreadTimes` counts in clock ticks (about 15.6 ms): one frame reads 0 or 1 tick, median of quantised values passes up to about 31 ms. Mean is unbiased; not looser than the median for this data |
| 2026-12-14 | Wall-time test in `speed_slow` though it runs about 1.5 s | Henry's answer names `speed_slow`; run alone (docs/TESTING.md) |
| 2026-12-14 | C2 negative: fixed-work loop (20 ms CPU), not a loop bounded by wall time | wall-bounded 20 ms loop under load 18 burns less CPU when preempted: 1 of 4 runs median 15.8 ms (pass). Fixed work is "slower code" as meant. eval C2 says so |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: 20 of 20 under `cargo build --release` of studio#019 worktree (own target dir), load 14.0 to 18.4: median 5.49 to 6.93 ms. Same time wall-time test: 17.7, 19.7, 18.7 ms (fail, as expected under load) |
| C2 | pass (fails as required): 20 ms CPU work per frame in `WaveformPanel::show` (7e6 iterations; median 5.66 ms without, 25.4 to 26.0 ms with, 3 of 3 fail). Not committed |
| C3 | pass: wall-time test alone, median 5.49 ms |
| C4 | pass (fails as required): 20 ms sleep per frame: wall-time 38.9 ms, fails; CPU-time test 6.0 ms, passes (sleep uses no CPU) |
| C5 | pass: comment at the test (single-thread note, clock per OS), TC-029-1, trailer |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, load 15) | 319 passed, 0 failed, 3 ignored |
| `cargo fmt --all --check` | clean |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`) | 1 error, not from 029: `crates/studio-core/tests/fallback.rs:21` `unwrap()` (from `31363a2`, rename to lohuwika). 029 code clean (`--keep-going`) |
| `cargo deny check` | advisories ok, bans ok, licenses ok, sources ok |

## Test changes

- TC-029-1: clock of the C4 test, wall time -> thread CPU time; limit and
  median unchanged; wall time kept as new `speed_slow` test. Own commit
  with trailer, comment at the test, `docs/TEST_CHANGES.md`. Board row
  "Test changes": by the caller on `dev`.

## Open points

- CI runs `cargo test --workspace --release --locked` with all tests in
  parallel, so the wall-time `speed_slow` test shares the CPU there. CI
  change (not done, `.github/` protected): skip `speed_slow` in the main
  step and run `--test gui -- speed_slow::waveform_redraw_wall_time
  --test-threads=1` as its own step.
  Done 2026-12-15 (Henry: A, `decisions/closed/2026-12-15-029-wall-time-ci-step.md`).
- Windows and macOS paths not run locally; CI covers them.
- Clippy error in `studio-core/tests/fallback.rs:21` on `dev`: fix needed
  before CI is green.
- Archive move, board (incl. TC-029-1 row), `LOCK.md`: by the caller at merge.
