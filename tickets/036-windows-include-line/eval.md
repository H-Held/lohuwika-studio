# 036 - Windows: line of an included file is marked in the case - Eval

## Setup

`cargo test --release --locked -p studio-core --test case_doc`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `line_number` with `C:\p\lib\models.inc:4: error: bad (line 4)`, case `C:\p\cases\rc.cir` | `None` (fails before the fix) |
| C2 | R2 | positive | `line_number` with `C:\p\cases\rc.cir:4: error: bad`, same case | `Some(4)` |
| C3 | R3 | positive | existing `case_doc.rs` tests | pass unchanged |

## Required tests

- `cargo test --release --locked -p studio-core --test case_doc`

## Done when

- All checks and required tests pass.
