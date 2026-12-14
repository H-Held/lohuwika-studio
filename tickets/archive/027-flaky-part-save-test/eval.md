# 027 - GUI test part_editor_saves_with_backup failed once - Eval

## Setup

Commands from `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | read `SUMMARY.md` | cause named with evidence (log, reproduction) |
| C2 | R2 | positive | `cargo test --release --locked -p lohuwika-studio --test library part_editor_saves_with_backup` | passes; file has `default = "4.7 kOhm"`, `.bak` = original |
| C3 | R2 | negative | product fix reverted locally (if product bug), or Save made to do nothing | test fails |
| C4 | R3 | positive | 200 runs of the `library` GUI tests, also with full CPU load | 0 failures |
| C5 | R2 | negative | `part_editor_save_errors_on_read_only_file` | `STU182` text unchanged, passes |

## Required tests

- all

## Done when

- All checks and required tests pass.
