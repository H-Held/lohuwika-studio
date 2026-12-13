# 023 - Read-only save tests fail when run as root - Eval

## Setup

Linux or Docker with Rust stable.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --workspace --locked` as root in Docker | all pass, `skipped: file writable` in the output |
| C2 | R2 | positive | same as normal user | all pass, save error checked |
| C3 | R2 | negative | as normal user, product code changed to ignore the write error (local experiment) | the tests fail |

## Required tests

- all

## Done when

- All checks and required tests pass.
