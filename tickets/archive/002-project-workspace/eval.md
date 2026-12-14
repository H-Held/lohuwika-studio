# 002 - Project workspace - Eval

## Setup

Rust 1.100.0, `cargo-deny` 0.22.2. Commands from the repository root. Tests use
temporary folders. GUI tests: `egui_kittest` as dev-dependency, version equal to
`eframe` (assumed `=0.37.0`, check it; licence MIT/Apache-2.0 must pass
`cargo deny`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test project creates` | five folders and `studio-project.toml` with exactly the three keys exist |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test project no_extra_files` | no other file or folder made |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test project opens` | name read, missing `results/` made again, other files byte-identical |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test project open_rejects_format` | `studio_project_format = "2.0"` gives exact `STU013` text, folder unchanged |
| C5 | R3 | positive | `cargo test -p studio-core --release --locked --test project name_accepts` | `a`, 64 chars, `My-Proj_1 b` accepted |
| C6 | R3 | negative | `cargo test -p studio-core --release --locked --test project name_rejects` | empty, 65 chars, `a/b`, ` a`, `a `, `CON`, `nul` give exact `STU010` text |
| C7 | R4 | positive | `cargo test -p studio-core --release --locked --test project open_missing_file` | folder without file: exact `STU012` text |
| C8 | R4 | negative | `cargo test -p studio-core --release --locked --test project create_nonempty` | exact `STU011` text, existing files unchanged, nothing added |
| C9 | R4 | negative | `cargo test -p studio-core --release --locked --test project readonly_parent` | exact `STU014` text, no leftover folder |
| C10 | R5 | positive | `cargo test -p studio-core --release --locked --test recent keeps_ten` | 11 adds give 10 entries, newest first, duplicate moves to top |
| C11 | R5 | negative | `cargo test -p studio-core --release --locked --test recent missing_and_broken` | missing path flagged `not found`, kept; broken `studio-recent.toml` gives empty list, no panic, no file deleted from disk |
| C12 | R6 | positive | `cargo test -p lohuwika-studio --release --locked --test gui start_screen` (kittest) | buttons "New project", "Open project" found; with a fake folder dialog returning a temp path, "New project" shows the project name and five folder entries |
| C13 | R6 | negative | `cargo test -p lohuwika-studio --release --locked --test gui start_screen_errors` | name `a/b`: dialog shows exact `STU010` text, no folder made; "Close project" then shows start screen |
| C14 | R6 | positive | manual: start app, create project, take a screenshot of start screen and project tree; time limit 30 s | screenshot shows buttons, recent list and tree; exit code 0 on close |
| C15 | R7 | negative | `cargo test -p lohuwika-studio --release --locked --test gui dialog_cancel` | dialog returns no path: state unchanged, no error shown |
| C16 | R1-R7 | positive | `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo deny check` | all exit 0 |

## Required tests

- `project`, `recent`, `gui` and all fast tests.

## Done when

- All checks and required tests pass. S1 stays open.
