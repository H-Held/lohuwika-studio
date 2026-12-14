# 029 - Waveform redraw test fails on a busy machine - Eval

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | 20 runs of the CPU-time test while `cargo build --release` of another worktree runs | 20 of 20 pass |
| C2 | R1 | negative | busy loop of 20 ms CPU work per frame added in `WaveformPanel::show` (local only, not committed): fixed number of iterations, calibrated by the CPU-time test itself. Not a sleep: a sleep uses no CPU time (decision `decisions/closed/2026-12-14-029-redraw-timing.md`). Not a loop bounded by wall time: on a busy machine it is preempted and burns less than 20 ms CPU | CPU-time test fails |
| C3 | R2 | positive | wall-time test `speed_slow::waveform_redraw_wall_time` run alone | passes |
| C4 | R2 | negative | 20 ms sleep per frame added in drawing (local only, not committed) | wall-time test fails |
| C5 | R3, R4 | positive | read comment at the test, `docs/TEST_CHANGES.md`, commit trailer | single-thread note, clock per OS, TC-029-1 row and `Test-Change: TC-029-1`; limit still 16 ms |
