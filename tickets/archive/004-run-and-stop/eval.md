# 004 - Run a simulation case and stop it - Eval

## Setup

Rust 1.100.0. Real engine: build `lohuwika` from the LoHuWiKa `dev` checkout
(`cargo build --release --locked -p lohuwika-cli`) and set `LOHUWIKA_BIN` to it.
Tests marked `needs_engine` fail with a clear message when `LOHUWIKA_BIN` is
unset (they are not skipped silently). `fake-engine` tests need no engine.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test run fake_runs_ok` | state `Running` then `Finished`, result file exists |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test run no_engine_logic` (greps crate sources for `lohuwika_core`, `lohuwika_spice` dependency in `Cargo.toml`) | no dependency on engine crates; fails on a temporary copy that adds one |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test run finds_by_env` | path from `LOHUWIKA_BIN` used |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test run engine_missing` | exact `STU030` text, no result file |
| C5 | R3 | positive | `cargo test -p studio-core --release --locked --test run result_name_unique` | two runs give two files, first unchanged |
| C6 | R3 | negative | `cargo test -p studio-core --release --locked --test run never_overwrites` | existing result of same second gets a suffix, bytes unchanged |
| C7 | R4 | positive | `cargo test -p studio-core --release --locked --test run stop_removes_partial` (fake engine writes then sleeps) | state `Stopped`, partial file gone, older result still there, no process left |
| C8 | R4 | negative | `cargo test -p studio-core --release --locked --test run stop_hanging` (fake engine ignores signals), time limit 10 s | killed within 3 s, state `Stopped` |
| C9 | R5 | positive | `cargo test -p studio-core --release --locked --test run failure_reported` (fake exit code 2, stderr `boom`) | state `Failed`, exact text `simulation failed: boom`, no result file kept |
| C10 | R5 | negative | `cargo test -p studio-core --release --locked --test run start_error` (path is a directory) | exact `STU033` text, state `Idle` |
| C11 | R6 | negative | `cargo test -p studio-core --release --locked --test run second_run_rejected` | exact `STU032` text, first run unaffected |
| C12 | R6 | negative | `cargo test -p studio-core --release --locked --test run case_missing` | exact `STU034` text, no process started |
| C13 | R7 | positive | `cargo test -p lohuwika-studio --release --locked --test gui run_does_not_block` (kittest, fake engine sleeping 2 s) | 60 frames render during the run, Stop button usable |
| C14 | R7 | negative | `cargo test -p lohuwika-studio --release --locked --test gui close_stops_run` | closing the app stops the process; no process left |
| C15 | R8 | positive | `cargo test -p studio-core --release --locked --test run needs_engine_equals_cli` | result file byte-identical to `lohuwika run -o` on the example netlist |
| C16 | R8 | negative | same test with one byte of the Studio result changed in a temporary copy | comparison reports the difference (test detects it) |
| C17 | R1-R7 | positive | manual: run a case, press Stop, run again; screenshot of running state and result list; time limit 60 s | screenshot shows state line "Running" then "Stopped" and a result entry |
| C18 | R6 | positive | `cargo test -p studio-core --release --locked --test run run_after_finish` | after `Finished` a new run starts, no `STU032` |

## Required tests

- `run`, `gui` and all fast tests. `needs_engine_equals_cli` needs `LOHUWIKA_BIN`.

## Done when

- All checks and required tests pass. S1 stays open.
