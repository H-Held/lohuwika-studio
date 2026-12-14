# 009 - Start lohuwika-emu with a run - Eval

## Setup

`cargo build --release --locked`. Fake `lohuwika-emu` and fake `lohuwika` test programs (as in studio#004 tests). Real run for C9: Linux, LoHuWiKa and emu `dev` builds.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | fake emu lists 3 targets | target list in settings shows exactly these 3 |
| C2 | R2 | positive | run with firmware (fakes) | emu started with ELF and port, LoHuWiKa args contain `--cosim` and `--events`, state `Finished` |
| C3 | R3 | positive | after C2: process list | no `lohuwika` or `lohuwika-emu` child left |
| C4 | R4 | positive | case without firmware | emu not started |
| C5 | - | negative | emu path missing | `STU080` exact text, no process started |
| C6 | - | negative | fake emu protocol 99 | `STU081` exact text |
| C7 | R2 | negative | fake emu never listens | after 5 s ±0.5 s `STU082`, emu process gone |
| C8 | R3 | negative | fake emu exits at 50 % | `STU083: firmware simulation stopped: error E1023 ...`, partial result marked, no process left within 3 s |
| C9 | R2 | positive | real ESP32 demo (emu#020, LoHuWiKa#058) on Linux, `speed_slow` | `Finished`, result equals CLI run (studio#011 compares) |
| C10 | R1 | negative | fake `list-targets` exits 1 | `STU084: cannot read targets: <first line>`, list empty |
| C11 | R4 | negative | case without firmware, emu missing | run `Finished`, no `STU080` |

## Required tests

- `all`

## Done when

- All checks pass, GUI thread never blocks (no `sleep` on UI thread, grep test of studio#004 still passes).
