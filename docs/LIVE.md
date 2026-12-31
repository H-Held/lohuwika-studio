# Live Monte Carlo view

Studio#022. Watch a Monte Carlo analysis grow: histograms, statistics, yield
and the worst runs update while the runs go on.

**Interface: LoHuWiKa spec.** Command line, line kinds, keys and
`live_version` are defined by LoHuWiKa, not here:
[docs/api/live.md](https://github.com/H-Held/lohuwika/blob/dev/docs/api/live.md)
(LoHuWiKa#112). This file only says what Studio does with it. Engine-facing
code: `crates/studio-core/src/live.rs` only.

## Panel

- Menu bar button "Live" opens the panel "Live Monte Carlo" (right).
- "Runs" (1 to 100 000, default 1000) and "Start Monte Carlo": `lohuwika run
  --mc <runs> --live stdout <case>` of the selected case. Disabled without a
  case and while the engine is incompatible.
- "Port" and "Attach": reads a stream that already runs, for example of
  `lohuwika run --mc 1000 --live tcp:127.0.0.1:9000 <netlist>` started by
  hand. "Stop stream" ends the process or the connection.
- Status line: `Running: <done> of <total> runs`, `Finished: ...`,
  `Stopped: ...` or an error. The last state stays visible after the end.
- Per measurement: `min`, `max`, `mean`, `σ` and a histogram of 20 bins.
  Then the yield as a number and a bar (`Yield -` without a `.check`), and
  the 10 worst runs (`run <k>  <check>  margin <m>`).
- A click on a worst run opens its waveform. Studio runs `lohuwika run --mc
  <run> --seed <seed> -o <dir>/ <case>`; LoHuWiKa gives this run again as
  its last one and writes `<dir>/<run>.csv`. `<dir>` is
  `results/<case stem>-mc-<UTC time>/`, one per started analysis. A second
  click on the same run takes the file. An attached stream has no netlist:
  its runs cannot be opened.

## Layout checks while placing

Studio#041. `lohuwika live` (LoHuWiKa#113) checks a KiCad board after every
save. Start it by hand and attach to its port:

```sh
lohuwika live board.kicad_pcb --live tcp:127.0.0.1:9000
```

- One table per check: its totals and the values that changed since the last
  result: entry, value, before, after, trend. At most 100 rows, then
  `and <n> more`. A check Studio does not know is a table like the others.
- Changed values are highlighted for 2 s, with `new` in the first column.
- With `--netlist` and `--mc` the statistics of the runs are below the tables.
- Status line: `Running: board state <rev>, <done> of <total> runs`.
- `error` lines are red lines below the status, for example `error E1420:
  cannot read board after save (<reason>)`. Tables and statistics stay. The
  next board state removes the error. A table of an older state than the
  newest says `of board state <rev>`.

## Stream

- Studio starts with `--live stdout`, not `tcp:`. Reason: a short analysis can
  end before a TCP reader connects (LoHuWiKa#112 SUMMARY); standard output
  has every line.
- Studio computes no statistics. Everything shown comes from the last
  `mc_stats` line. Of the `mc_run` lines Studio keeps only the seed and the
  counts.
- Updates of the view: at most 10 per second (every 100 ms); the end of the
  stream at once. Lines are read on their own thread; the window never
  waits.
- Lines before `hello`, unknown kinds and lines that are not JSON are
  skipped.
- `board_rev` (LoHuWiKa#113, optional): a line of an older revision than the
  newest one is ignored. A newer revision replaces the runs; a layout table
  stays until the next line of its check. An `error` line replaces nothing.
  Lines without `board_rev` (LoHuWiKa#112) are always read.
- End: all runs arrived (`done` equals `total` in the last `mc_stats`):
  `Finished`, whatever the exit code (exit 3 is a yield below 100 %).
  Otherwise `STU220`.

## Messages

| Case | Text |
|---|---|
| STU220 | `live stream ended: <reason>`: the error line of `lohuwika`, `connection closed` or the I/O error. Last state stays visible |
| STU221 | `live stream version <v> not supported (need 1)`: `hello` with another `live_version`. Nothing is shown; the stream is ended |
| STU222 | `cannot connect to the live stream on port <port>: <reason>` (time limit 2 s) |
| 0 runs | `no runs` |

## Limits

- `lohuwika live` is not started by Studio. When it ends before all runs are
  in, or without runs, the status is `STU220` with `connection closed`.
- Of the layout findings only the number is shown (`findings`). `params`
  lines are not shown.
- The rerun of run k computes runs 1 to k again.
