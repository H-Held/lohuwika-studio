# 010 - Pin and UART view - Eval

## Setup

`cargo build --release --locked`. Events test files in `crates/studio-core/tests/data/events/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | kittest with events of 20 edges | one digital row, 20 edges at the file times |
| C2 | R2 | positive | UART bytes `tick 0\r\n` | console line `tick 0` with time of `t` byte |
| C3 | R2 | positive | byte 0x07 | shown as `\x07`; hex view shows `07` |
| C4 | R3 | positive | click line | cursor time equals line time |
| C5 | R4 | positive | pin names | row label `GPIO2 (led_a)` style from config |
| C6 | R1 | negative | events file removed | `STU090` exact text, analog curves shown |
| C7 | - | negative | line 7 not JSON | `STU091: events ... line 7: ...`, lines 1–6 shown |
| C8 | R2 | negative | invalid UTF-8 byte 0xFF | shown `\xFF`, no panic |
| C9 | R3 | negative | click on console header | cursor unchanged |
| C10 | R4 | negative | event pin not in config | label pin name plus `(no net)` |
| C11 | R1 | positive | `pwm` at t 0.001 s (`period_ps` 1000000000, `high_ps` 250000000, `high`), `edge` 0 at 0.004 s | rising at 0.001, 0.002, 0.003 s, falling at 0.00125, 0.00225, 0.00325 s, low from 0.004 s |
| C12 | R1 | positive | `pulses` items `[1,1000000],[0,2000000],[1,1000000]`, idle 0, at t 0.002 s | high 0.002-0.002001 s and 0.002003-0.002004 s, else low |
| C13 | R1 | negative | `pwm` with `high_ps` 0; a `power` event of pin `cpu` | constant low without edges; no row `cpu`, no `STU091` |
| C14 | R1 | positive | `pwm` with `pin_n`, `period_ps` 1000000000, `high_ps` 250000000, `dead_ps` 1000000, `high`, t 0.001 s | `pin` high 0.001001-0.00125 s, `pin_n` high 0.001251-0.002 s; never both high |
| C15 | R1 | negative | same without `pin_n` | no second row |

## Required tests

- `all`

## Done when

- All checks pass.
