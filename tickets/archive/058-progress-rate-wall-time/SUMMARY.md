# 058 - Summary

## Result

`progress::progress_rate` (C11 of studio#005) measures the CPU time of the
GUI thread per frame (crate `cpu-time`), as studio#022 and #029. Limit 50
ms for the slowest frame, at least 10 shown values and 100 % at the end
unchanged. The wall-time check stays as new
`progress::speed_slow::progress_rate_wall_time` (50 ms, slowest frame),
run alone in full-run step 2. Both share the helper `progress_rate_slowest`.
Test change TC-058-1: comment at the test, `docs/TEST_CHANGES.md`, board,
here, commit 828cc90 (`Test-Change: TC-058-1`). Docs: `docs/TESTING.md`,
"Progress frame time". `eval.md` was missing; written from `rd.md`.

## Decisions

- 2026-12-26: both clocks, not one. Reason: CPU time alone does not see a
  frame that blocks (a sleeping thread uses no CPU; ticket edge case). Wall
  time next to other tests fails by load: 245 ms in CI run 51920512216,
  again in 51941646481.
- 2026-12-26: class `speed_slow` for the wall-time test by the rule "wall
  time needs the machine for itself" (as studio#029), not by duration
  (about 1.5 s per test).

## Rejected approaches

- Median instead of the slowest frame: loosens "each frame under 50 ms".

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test gui -- progress::progress_rate progress::speed_slow --test-threads=1`, 3 times | `test result: ok. 2 passed; 0 failed`, 3.09 to 3.10 s |
| same, 60 ms busy loop in `progress_panel` (local only, C2) | both FAILED: `CPU time 60.710142ms`, `wall time 60.903814ms` |
| same, 60 ms sleep in `progress_panel` (local only, C3) | `progress_rate ... ok`, `progress_rate_wall_time ... FAILED`: `wall time 63.922009ms` |
| `scripts/full-test.sh -j 4`, merged with `origin/dev` | `full run: ok`; 600 passed, 0 failed, 13 ignored; slow step 2 passed; 615 listed tests, none missing |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |

## Test changes

TC-058-1, see Result.

## Open points

- CI does not run `speed_slow::progress_rate_wall_time`: the step "Test
  (wall time, alone)" in `.github/workflows/rust.yml` names only
  `speed_slow::waveform_redraw_wall_time`, and its comment says "The only
  speed_slow test". `.github/` is protected.
  Done on 2026-12-30 after the decision `2026-12-26-058-ci-wall-time-step` (A, Henry).

## Version impact

None (test only).

Last complete `PROGRESS.md`: commit 828cc90.
