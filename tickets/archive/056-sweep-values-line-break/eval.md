# 056 - Stimulus editor: a list sweep value with a line break and `\` or `"` changes on an edit - Eval

## Setup

`cargo test --release --locked -p studio-core --test stimuli`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | values `a\nb\\c`, `a\nb"c`, `a b\u0001\\c`: `set_values_text(values_text())` | same values; failed before the fix |
| C2 | R1 | positive | the same values in a `[[sweep]]`, an edit of another value | file keeps the three strings |
| C3 | R2 | positive | `["1 k", "2 k"]`, `["1k", "2.2k"]` | line as now (`"1 k" "2 k"`, `1k 2.2k`) |

## Required tests

- `cargo test --release --locked -p studio-core --test stimuli`

## Done when

- All checks and required tests pass.
