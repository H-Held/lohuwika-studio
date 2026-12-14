# 001 - Rust GUI base - Eval

## Setup

Rust 1.100.0, `cargo-deny` 0.22.2. Commands from the repository root. Build:
`cargo build --release --locked`. App: `target/release/lohuwika-studio`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test state opens_and_closes`, same with `quit_sets` | pass |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test state rejects` | exact `STU003` text, state unchanged |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test version accepts` | pass |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test version rejects` | exact `STU001` and `STU002` texts |
| C5 | R3 | positive | `cargo test -p studio-core --release --locked --test about shows` | Studio version and exact engine line |
| C6 | R3 | negative | `cargo test -p studio-core --release --locked --test about contains_no` | no other line, no engine or API version number |
| C7 | R4 | positive | start the app, read the window title, take a screenshot, close the window normally; time limit 30 s each | title `LoHuWiKa Studio`, menus "File" and "Help" visible, exit code 0, no process left |
| C8 | R4 | negative | `cargo test -p lohuwika-studio --release --locked`; start the app with `WGPU_BACKEND=noop`, time limit 30 s | test: exact `STU004` text for a start error; app: exit code 1, stderr starts with `error STU004: cannot start: `, no process left |
| C9 | R5 | positive | `cargo deny --locked check` | exit 0 |
| C10 | R5 | negative | temporary copy without the exception: `cargo deny --locked check licenses` | exit not 0, `epaint_default_fonts` rejected |
| C11 | R6 | positive | `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --release --locked` | all exit 0 |
| C12 | R6 | negative | temporary copy: change the expected engine line in a test, run the tests | the test fails on its assertion |

CI on GitHub runs only after the first push. Until then: not tested.

## Required tests

- all

## Done when

- All checks and required tests pass. S0 is still open.
