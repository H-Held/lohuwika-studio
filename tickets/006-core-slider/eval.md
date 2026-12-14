# 006 - CPU core slider - Eval

## Setup

Rust 1.100.0. `fake-engine` records its arguments. Real engine check needs
LoHuWiKa `dev` with LoHuWiKa#008 (`LOHUWIKA_BIN`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test threads saves_and_loads` | value 4 written as `threads = 4`, read back 4; Auto writes no key or `"auto"` |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test threads rejects_invalid` | `0`, `-1`, `"abc"`, `1.5` give exact `STU051` text, project opens with Auto, file bytes unchanged |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test threads passes_option` | fake engine gets `--threads 4`; with Auto gets `--threads auto` |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test threads never_omits` | no run without a `--threads` argument |
| C5 | R3 | positive | `cargo test -p lohuwika-studio --release --locked --test gui core_slider` (kittest, cores forced to 8 by trait) | positions Auto, 1..8; label `8 cores available`; dragging to 3 saves `threads = 3` |
| C6 | R3 | negative | `cargo test -p lohuwika-studio --release --locked --test gui core_slider_bounds` | cannot reach 0 or 9; with `available_parallelism` failing: only Auto and 1 |
| C7 | R3 | positive | `cargo test -p lohuwika-studio --release --locked --test gui change_during_run` | text says the change applies to the next run; running process arguments unchanged |
| C8 | R4 | negative | `cargo test -p lohuwika-studio --release --locked --test gui saved_above_cores` (file 64, cores 8) | exact text `Saved value 64 is higher than the 8 cores here, using 8.`; file bytes unchanged |
| C9 | R5 | negative | `cargo test -p studio-core --release --locked --test threads no_thread_code` | sources contain no `rayon` and no simulation thread pool; the test fails on a temporary copy that adds one |
| C10 | R6 | negative | `cargo test -p studio-core --release --locked --test threads old_engine` (fake exit 2, `unknown option`) | exact `STU050` text, state `Failed` |
| C11 | R2 | positive | `cargo test -p studio-core --release --locked --test threads needs_engine_threads` with real `lohuwika` (LoHuWiKa#008) | run with 2 finishes, result byte-identical to run with `auto` |
| C12 | R3 | positive | manual: move the slider, restart the app, open the project; screenshot; time limit 60 s | slider at the saved value |
| C13 | R4 | positive | `cargo test -p lohuwika-studio --release --locked --test gui saved_within_cores` (file 4, cores 8) | slider at 4, no warning text, file bytes unchanged |
| C14 | R5 | positive | `cargo test -p studio-core --release --locked --test threads engine_output_unchanged` (fake engine with `--threads 4`) | result file byte-identical to the file the engine wrote; Studio shows the engine-reported value unchanged and adds nothing |
| C15 | R6 | positive | `cargo test -p studio-core --release --locked --test threads new_engine_no_error` (fake accepts `--threads`) | no `STU050`, state `Finished` |

## Required tests

- `threads`, `gui` and all fast tests.

## Done when

- All checks pass with the real engine. S1 stays open.
