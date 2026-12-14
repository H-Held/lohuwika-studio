# 008 - Waveform viewer - Eval

## Setup

`cargo build --release --locked`. Result CSV files in `crates/studio-core/tests/data/results/`. GUI tests with `egui_kittest`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-app --release --locked --test gui waveform_opens` | 4 signals on, list shows all columns |
| C2 | R2 | positive | kittest: zoom box 1–2 ms, then "fit all" | x range 1–2 ms, then full range |
| C3 | R3, R5 | positive | kittest: cursor at row time t of CSV | shown value equals CSV value exactly |
| C4 | R4 | positive | bench test `speed_medium` 20 × 1e6 points | frame time < 16 ms (median of 50) |
| C5 | R6 | positive | export PNG | file exists, size equals view size |
| C6 | - | negative | CSV without header | `STU070: result ... cannot be read: ...`, no panic |
| C7 | - | negative | CSV with `abc` in line 50 | `STU071: result ... line 50: not a number 'abc'`, rows 1–49 shown |
| C8 | - | negative | header-only CSV | text `no data in result` |
| C9 | - | positive | `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| C10 | R1 | negative | result with 2 signals | 2 on, no empty entries |
| C11 | R2 | negative | zoom box of 0 width | range unchanged |
| C12 | R3 | negative | cursor outside data | value `-`, no extrapolation |
| C13 | R4 | negative | 1-sample spike in 1e6 points | spike visible at full height after decimation |
| C14 | R5 | negative | cursor between samples | value of nearest sample, not interpolated |
| C15 | R6 | negative | export to unwritable path | `STU072: cannot write <path>: <reason>` |

## Required tests

- `all`

## Done when

- All checks pass.
