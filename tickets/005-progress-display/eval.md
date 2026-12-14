# 005 - Live progress bar with pattern and cache status - Eval

## Setup

Rust 1.100.0. `fake-engine` from studio#004 emits scripted `--progress=json`
lines for parser and GUI checks. Check C10 uses the real `lohuwika` from LoHuWiKa
`dev` (`LOHUWIKA_BIN`). Field names in the steps follow LoHuWiKa#019; change
them there first.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test progress parses_events` | events give fraction, time, patterns, hits, misses exactly as in the input |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test progress ignores_unknown_fields` and `... rejects_wrong_types` | unknown extra field ignored; `"fraction":"half"` is a problem line, no panic |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test run progress_flag_passed` | fake engine receives `--progress=json` |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test progress plain_lines_kept_as_log` | text line `warning: x` is in the log, run state unchanged |
| C5 | R3 | positive | `cargo test -p lohuwika-studio --release --locked --test gui progress_panel` (kittest) | after events 0.25 and 0.5: text `50 %`, `Patterns found: 3`, `Cache: 10 hits, 2 misses` |
| C6 | R3 | negative | `cargo test -p lohuwika-studio --release --locked --test gui progress_waiting` | before first event: text `Waiting for engine...`, no percent |
| C7 | R4 | negative | `cargo test -p studio-core --release --locked --test progress monotonic_and_range` | sequence 0.5, 0.3, 1.7, -0.1 leaves bar at 0.5; 3 problem lines logged |
| C8 | R4 | positive | same test, sequence 0.1, 0.5, 1.0 | bar 0.1, 0.5, 1.0 |
| C9 | R5 | negative | `cargo test -p studio-core --release --locked --test progress old_engine` (fake exit 2, stderr names the unknown option) | exact `STU040` text, no retry, state `Failed` |
| C10 | R1-R6 | positive | `cargo test -p studio-core --release --locked --test progress needs_engine_progress` with real `lohuwika` | at least 2 events, last fraction 1.0, no problem line |
| C11 | R3 | positive | `cargo test -p lohuwika-studio --release --locked --test gui progress_rate` | 100 events in 1 s: UI state updated at least 10 times, frame time under 50 ms |
| C12 | R6 | positive | `cargo test -p studio-core --release --locked --test progress end_states` | `Finished` 100 %; `Stopped` keeps last value |
| C13 | R3 | positive | manual: run a long case, screenshot at about 50 %; time limit 120 s | screenshot shows bar, patterns line, cache line |
| C14 | R2 | negative | `cargo test -p studio-core --release --locked --test progress long_line` | 70 KiB line dropped, log note, run continues |
| C15 | R5 | positive | `cargo test -p studio-core --release --locked --test progress new_engine_no_error` (fake accepts the option) | no `STU040`, state `Running` then `Finished` |
| C16 | R6 | negative | `cargo test -p studio-core --release --locked --test progress failed_not_hundred` (events up to 0.4, then exit 2) | state `Failed`, bar stays at 40 %, never shows 100 % |

## Required tests

- `progress`, `run`, `gui` and all fast tests.

## Done when

- All checks pass with the real engine. S1 stays open.
