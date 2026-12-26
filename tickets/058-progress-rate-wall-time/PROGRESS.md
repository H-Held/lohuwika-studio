# 058 - Progress

Updated: 2026-12-26 12:25 UTC

## State

Done on the branch, full run next. As studio#029 (TC-029-1): `progress_rate` measures the CPU
time of the GUI thread per frame (crate `cpu-time`, limit 50 ms and "every
frame" unchanged). The wall-time check stays as new
`speed_slow::progress_rate_wall_time` (50 ms, every frame), run alone in
full-run step 2.

## Next step

Full run (`scripts/full-test.sh`) under the shared lock, CI, merge.

## Decisions and assumptions

- 2026-12-26: both, CPU time and wall time alone, not one of them. Reason:
  CPU time alone does not see a blocking read (a sleeping thread uses no
  CPU), which the ticket's edge case asks for; wall time next to other
  tests fails by load (CI runs 51920512216, 51941646481).
- 2026-12-26: `eval.md` was missing; written from `rd.md`.
- 2026-12-26: class `speed_slow` for the wall-time test by the rule "wall
  time needs the machine for itself" (docs/TESTING.md, full-run step 2,
  as studio#029), not by duration (about 1.5 s). The CI step "Test (wall
  time, alone)" names only the waveform test and `.github/` is protected:
  CI does not run the new test. Open point for Henry.

## Rejected approaches

- Median instead of the slowest frame: loosens "each frame under 50 ms".

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test gui -- progress::progress_rate progress::speed_slow --test-threads=1`, 3 times | `test result: ok. 2 passed; 0 failed`, 3.09 to 3.10 s (each test about 1.5 s) |
| same, 60 ms busy loop in `progress_panel` (local only, C2) | both FAILED: `CPU time 60.710142ms`, `wall time 60.903814ms` |
| same, 60 ms sleep in `progress_panel` (local only, C3) | `progress_rate ... ok`, `progress_rate_wall_time ... FAILED`: `wall time 63.922009ms` |

## Test changes

TC-058-1: see State. Recorded at the test, in `docs/TEST_CHANGES.md`, on
the board, here and in the commit (`Test-Change: TC-058-1`).

## Open problems

- CI does not run `speed_slow::progress_rate_wall_time` (see Decisions).
  Needs one line in `.github/workflows/rust.yml`: Henry.
