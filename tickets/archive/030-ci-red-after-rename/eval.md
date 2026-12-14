# 030 - CI red after the rename - Eval

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | clippy `-D warnings` (rust 1.100) | clean |
| C2 | R1 | positive | `cargo test -p studio-core --test fallback` | 5 passed |
| C3 | R1 | positive | CI of the branch | all jobs green |
