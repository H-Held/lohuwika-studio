# 058 - `progress::progress_rate` wall time on busy runners - Eval

Written by the lock holder on 2026-12-26: the ticket had no `eval.md`.

## Setup

```sh
cargo test --release --locked -p lohuwika-studio --test gui -- progress::progress_rate progress::speed_slow --test-threads=1
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | setup command, code unchanged | `progress_rate` and `speed_slow::progress_rate_wall_time` pass |
| C2 | R1 | negative | local mutation: 60 ms busy loop in `progress_panel` (`crates/studio-app/src/lib.rs`) | `progress_rate` fails with `CPU time` over 50 ms |
| C3 | R1 | negative | local mutation: 60 ms sleep in `progress_panel` | `speed_slow::progress_rate_wall_time` fails with `wall time` over 50 ms |
| C4 | R2 | positive | read `docs/TEST_CHANGES.md` | row TC-058-1 with both CI runs; limit 50 ms unchanged |

## Required tests

- `progress::progress_rate`, `progress::speed_slow::progress_rate_wall_time`

## Done when

- All checks and required tests pass.
