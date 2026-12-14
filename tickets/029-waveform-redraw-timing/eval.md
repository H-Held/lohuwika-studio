# 029 - Waveform redraw test fails on a busy machine - Eval

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | 20 runs of the test while `cargo build` of another worktree runs | 20 of 20 pass |
| C2 | R1 | negative | 20 ms sleep added per frame (local only) | test fails |
