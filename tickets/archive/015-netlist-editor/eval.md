# 015 - Netlist editor with error display - Eval

## Setup

`cargo build --release --locked`. Fake `lohuwika` from studio#004 tests that prints `error E1002: .meas x: bad (line 7)`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | kittest: open netlist | line numbers, comment line coloured as comment |
| C2 | R1 | positive | type, undo, redo | text returns to each state |
| C3 | R2 | positive | edit, Run | file saved before run, `*` gone |
| C4 | R2 | negative | edit without save | title has `*`, file on disk unchanged |
| C5 | R3 | positive | fake error at line 7 | line 7 marked, click jumps to line 7 |
| C6 | R3 | negative | grep `studio-core` for SPICE parsing | no parser of directives or elements (only `line <n>` regex) |
| C7 | R4 | negative | LoHuWiKa without check command | button hidden |
| C8 | R5 | positive | New case | template has `.tran` |
| C9 | - | negative | change file on disk while open | `STU130` dialog with both choices |
| C10 | - | negative | save to read-only file | `STU131: cannot save ...`, text kept |
| C11 | - | negative | error at line 999 in 10-line file | in error list, no jump, no panic |

## Required tests

- `all`

## Done when

- All checks pass.
