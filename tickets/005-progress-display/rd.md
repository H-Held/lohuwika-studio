# 005 - Live progress bar with pattern and cache status

- Status: blocked
- Difficulty: hard (stream parsing, UI updates from a running process, depends on an engine protocol that is not fixed yet)
- Task: S1 (part, S1 stays open)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/005-progress-display
- Merge into: dev
- Needs: studio#004 (runner on `dev`); LoHuWiKa#019 (`lohuwika run --progress=json`: progress, detected recurring patterns, cache status)
- Related: studio#006, LoHuWiKa#031 (period cache: real cache values; until then `enabled:false`)
- Decision: none
- Version impact: Y

## Goal

While a simulation runs the user sees a progress bar and live numbers: share
done, simulated time, the state of the recurring-pattern detection and how the
cache is used. No guessing from Studio: all numbers come from the engine.

## Requirements

- R1: `studio-core`: `ProgressParser` reads the line stream of
  `lohuwika run --progress=json`: one JSON object per line on **stderr**. Fields
  are defined by LoHuWiKa#019 R2-R5; this ticket uses that definition and must
  not invent a second one. Used: `event` (`start`, `progress`, `done`),
  `fraction` (`0.0..=1.0` or `null`), `t`, `done.status` (`ok`, `error`),
  `patterns.status`, `patterns.period_s` (number or `null`),
  `patterns.cache.hits`, `patterns.cache.misses`.
- R2: `CliRunner` (studio#004) adds `--progress=json --progress-interval 0.1` and
  feeds stderr lines to the parser. Non-JSON lines are kept as log text, they do not stop the run.
- R3: GUI: progress bar with percent text, line "Pattern: <status>, period
  <period_s> s" (`null`: "-"), line "Cache: <hits> hits, <misses> misses".
  Apply new events within 100 ms without blocking. Before the first event: bar in "starting" state
  ("Waiting for engine...").
- R4: Bar never goes backwards, never above 100 %. Event with fraction outside
  `0.0..=1.0` is dropped and counted as a problem line (log), the bar stays.
  A smaller valid value or `null` leaves the bar and is no problem.
- R5: Engine without progress support (option rejected): Studio does not retry
  without `--progress=json`. It shows `STU040`.
- R6: At the end of a run the bar shows 100 % for `Finished`, and the last
  value for `Stopped` or `Failed`.

## Edge cases and errors

- `STU040`: `this LoHuWiKa engine does not support progress output. Update LoHuWiKa to a version that supports --progress=json`
  (detected from exit code 2 and the stderr text for an unknown option; exact
  rule from LoHuWiKa#019).
- Line longer than 64 KiB: dropped with a log note, no crash.
- Broken JSON line: log text, run continues.
- Pattern or cache fields missing in an event: shown as "-", bar still works.

## Affected areas

- `crates/studio-core/`: `progress.rs`, `runner.rs`, tests.
- `crates/studio-app/`: progress panel.
- `CHANGELOG.md`, `README.md`.

## Out of scope

- Changes of the engine. LoHuWiKa#019 delivers the output.
- Pattern details view, plots (S2).

## Decisions and assumptions

- 2026-12-03: ticket is `blocked` until LoHuWiKa#019 is on LoHuWiKa `dev`.
  Field names above are assumed and must be replaced by the real ones before
  work starts.
- 2026-12-21: names taken from LoHuWiKa#019 R1-R5 (not merged yet, check again
  at start). It has no pattern count, so status and period are shown. Engine
  default interval 0.5 s, so Studio asks for 0.1 s.
