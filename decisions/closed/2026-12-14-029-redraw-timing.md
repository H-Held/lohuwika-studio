# 029: how should the 16 ms redraw test of 008 measure time?

- Ticket: studio#029
- Asked: 2026-12-14, DennisPockrandt
- Status: closed

## Question

008 C4 asks frame time < 16 ms (median of 50) for 20 signals x 1e6
points, measured as wall time. On a busy machine (load 13 to 42) it
gives 18 to 40 ms; alone 6 to 13 ms. CI has passed so far. Which way?

## Options

| Option | Consequences |
|---|---|
| A: measure CPU time of the drawing thread instead of wall time, limit stays 16 ms | stable under load; still catches slower code; on Windows/macOS needs a thread-time call per OS |
| B: keep wall time, move the test to `speed_slow` and run it only alone | no change of method; fails still if someone runs it with other work |
| C: keep wall time, limit 16 ms only when load is low, else skip with a note | stable; on a busy machine the check is skipped |

## Recommendation

A (the limit and its meaning "draw time per frame" stay; only the clock
changes). This counts as a test change (TC entry); the limit itself is
not loosened.

## Blocked

studio#029.

## Can continue

Everything else.

## Answer

Henry, 2026-12-14: A, with changes.

- Limit 16 ms stays. Clock: CPU time of the drawing thread.
- Also keep the wall-time measurement as a separate `speed_slow` test, run
  alone. It shows what the user feels (waiting for GPU, compositor).
- Comment at the test: drawing is single-threaded today (no rayon, no
  `thread::spawn` in the waveform code, checked 2026-12-14). If drawing gets
  worker threads, the measurement must count their CPU time too, or the test
  misses slower code. CPU time of the whole process was rejected: `cargo
  test` runs other tests in the same process.
- Negative check: a 20 ms busy loop per frame must fail it. A sleep does
  not use CPU time and is no longer a valid negative check.
- Test change: TC entry, limit not loosened.
