# 039 - Missing tests for waveform panes, test runner and editor details - Eval

## Setup

`cargo test --workspace --release --locked`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | switch to a pane per signal | one pane per shown signal |
| C2 | R1 | negative | one pane mode | one pane for all signals |
| C3 | R2 | negative | turn off every signal | `NO_SIGNAL` text shown |
| C4 | R3 | positive | hover a failing row | `OPEN_AT_FAILURE` text |
| C5 | R4 | positive | colours of `Unchecked`, `Error`, `Stopped`, `Queued` | expected colours |
| C6 | R5 | negative | `UNDO_MAX + 1` edits | `UNDO_MAX` undo steps, oldest dropped |
| C7 | R6 | positive | `line_of` at 0, after `\n`, past the end | 1, 2, number of line ends + 1 |

## Required tests

- All new tests.

## Done when

- All checks and required tests pass.
