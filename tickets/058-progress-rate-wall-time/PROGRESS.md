# 058 - Progress

Updated: 2026-12-26 12:20 UTC

## State

Started. Plan as studio#029 (TC-029-1): `progress_rate` measures the CPU
time of the GUI thread per frame (crate `cpu-time`, limit 50 ms and "every
frame" unchanged). The wall-time check stays as new
`speed_slow::progress_rate_wall_time` (50 ms, every frame), run alone in
full-run step 2.

## Next step

Code, local mutations (busy loop and sleep in the progress panel),
`docs/TEST_CHANGES.md` TC-058-1, `docs/TESTING.md`, `eval.md`.

## Decisions and assumptions

- 2026-12-26: both, CPU time and wall time alone, not one of them. Reason:
  CPU time alone does not see a blocking read (a sleeping thread uses no
  CPU), which the ticket's edge case asks for; wall time next to other
  tests fails by load (CI runs 51920512216, 51941646481).
- 2026-12-26: `eval.md` was missing; written from `rd.md`.

## Rejected approaches

- Median instead of the slowest frame: loosens "each frame under 50 ms".

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

TC-058-1 (planned): see State.

## Open problems
