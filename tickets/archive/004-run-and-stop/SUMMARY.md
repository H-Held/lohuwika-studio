# 004 - Summary

- Result: done. Case list, Run, Stop, state line ("Idle", "Running: <case>",
  "Stopped", "Finished"), result list; File > Settings with the engine path
  (`lohuwika_path` in `studio-settings.toml`). Engine runs as own process
  `lohuwika run -o <result> <case>`; the GUI never waits for it.
- Core: `studio-core/src/run.rs` (`Runner`, `CliRunner`, `find_engine`,
  `reserve_result`, `RunControl`, `cases`, `results`), `settings.rs`,
  errors `STU030` to `STU034`; test helper `src/bin/fake-engine.rs`.
- Merged into: `dev` (2026-12-14)
- Version impact: Y
- Last complete progress: `tickets/004-run-and-stop/PROGRESS.md` on this
  branch before the merge (content below).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | `lohuwika_path` in `studio-settings.toml` next to `studio-recent.toml`; dialog File > Settings with one field | STU030 text names "Settings"; no settings ticket yet. Henry confirmed (a), 2026-12-11 |
| 2026-12-11 | **Deviation from R4:** Stop = immediate `Child::kill` (Windows `TerminateProcess`, Unix SIGKILL), not terminate plus kill after 2 s | no graceful signal without `unsafe` or a new crate; the engine writes nothing that needs a clean end; the partial file is removed anyway; C8 limit 3 s met. Henry confirmed (b) and asked to name it here, 2026-12-11 |
| 2026-12-11 | `needs_engine_equals_cli` is `#[ignore]`; with `--ignored` and no `LOHUWIKA_BIN` it fails | eval: not skipped silently. Henry (c), 2026-12-11: enough for now; CI step that builds LoHuWiKa = own ticket later |
| 2026-12-11 | everything in `run.rs`, no `runner.rs` | one small module. Henry confirmed (d) |
| 2026-12-11 | result reserved as empty file with `create_new` before the start | no race between two runs in the same second; never overwrites (R3). Henry confirmed (e) |
| 2026-12-11 | case = file in `cases/` (hidden skipped), sorted by name; results = `*.csv` in `results/`, newest first | ticket names no case format. Henry confirmed (f) |
| 2026-12-11 | C13/C14 with an in-process fake runner, not `fake-engine` | `CARGO_BIN_EXE_*` exists only in the package of the binary; process side tested in `studio-core` |
| 2026-12-11 | C16 = `compare_detects_one_changed_byte` | same comparison function as C15 |
| 2026-12-13 | Merged **without the C17 screenshot** | Henry (mail to Dennis, 2026-12-13): merge allowed, GUI still early; he sends the screenshot later and opens an own ticket if something must change |
| 2026-12-13 | Merge with `dev` (studio#003, #018, #023): `App::new` keeps the settings file and runner arguments; import/library tests pass a fake or CLI runner | runner is needed for the run panel; `CliRunner::new(None)` starts nothing until Run |

## Rejected approaches

- Terminate, then kill after 2 s: needs `unsafe` (Unix signal) or a new crate.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --locked` (after merge with `origin/dev` `05add41`) | 156 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.100, Docker) | clean |
| `cargo fmt --all --check` | clean |
| C15: `LOHUWIKA_BIN=<LoHuWiKa dev 6611115>/target/release/lohuwika cargo test --release --locked -p studio-core --test run needs_engine -- --ignored` (2026-12-11) | 1 passed (byte-identical CSV) |

## Test changes

- TC-004-1 in `docs/TEST_CHANGES.md`: two KiCad tests of studio#003 now
  expect the second, disabled "Run" button of the case run panel.

## Not verified, open points

- C17 manual screenshot: Henry sends it later. Picture 1: a case runs, state
  line shows "Running: ", Stop is clickable. Picture 2: after Stop and Run
  again, state line shows "Stopped" then "Finished", result list has at least
  one entry.
- CI step that builds LoHuWiKa for `needs_engine_equals_cli`: own ticket later
  (Henry, 2026-12-11).
