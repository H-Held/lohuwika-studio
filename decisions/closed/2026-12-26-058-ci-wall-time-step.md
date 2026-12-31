# 058: add the progress wall-time test to the CI wall-time step?

- Ticket: 058 (done)
- Asked: 2026-12-26, dennisclaude1
- Status: closed

## Question

May `.github/workflows/rust.yml` (protected) run the new test
`progress::speed_slow::progress_rate_wall_time` in the step "Test (wall
time, alone)", next to `speed_slow::waveform_redraw_wall_time`?

## Why it matters

058 split `progress::progress_rate` into a CPU-time check (runs with the
other tests) and a wall-time check (runs alone, like 029). `scripts/full-test.sh`
runs the wall-time check before every merge, but CI names only the waveform
test, so CI never runs the progress wall-time check. Its comment also says
the waveform test is the only `speed_slow` test, which is no longer true.

## Options

| Option | Consequences |
|---|---|
| A: add `--test gui -- progress::speed_slow::progress_rate_wall_time --test-threads=1` (one more line or a second command) and update the comment | CI covers both wall-time checks, about 1.5 s more |
| B: no change | Only the local full run covers the progress wall-time check |

## Recommendation

A. It is one line, and CI is the only check on Windows and macOS.

## Blocked

Nothing. 058 is merged.

## Answer

Henry, 2026-12-30 (chat with his AI): A.

Checked on 2026-12-30: `progress_rate_wall_time` passes on a laptop with 4 cores. If the limit of 50 ms gives false alarms on
shared runners, ask again.
