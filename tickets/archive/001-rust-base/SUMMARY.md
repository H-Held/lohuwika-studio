# 001 - Summary

- Result: Rust workspace with testable state model, version check, window with
  menus and about dialog. S0 is still open.
- Merged into: dev (locally; push after Henry's release)
- Version impact: Y
- Last complete progress: commit `8d86a213a5e96e2c7055c5c7fb8973cc731390e6`, `tickets/001-rust-base/PROGRESS.md`
- Lock: none. The remote had no branches yet.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-11-29 | `eframe` 0.37.0 with `wgpu`, feature `clipboard` off | Not needed. `error-code` (BSL-1.0) needs Henry's decision |
| 2026-11-29 | Only one licence exception: `epaint_default_fonts` | Only this package needs one |
| 2026-11-29 | Caller passes the supported MAJOR | No invented engine or API version |
| 2026-11-29 | Console window stays in release builds | Start errors are visible. Change before the first installer |
| 2026-11-29 | Crate version `0.0.0` | Henry decides the first release |

## Rejected approaches

- `u32::from_str` alone for versions: accepts `+1` and `01`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --release --locked` (3 runs) | 10 passed, 0 failed each time, all `fast` |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 10 passed, 0 failed |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |
| Copy without the exception: `cargo deny --locked check licenses` | exit 4, `epaint_default_fonts` rejected |
| Copy with a wrong engine line in the test | 1 failed on its assertion |
| Real start: title, screenshot, menus, close, quit | `LoHuWiKa Studio`, exit code 0 both times |
| Real start with `WGPU_BACKEND=noop` | exit code 1, `error STU004: cannot start: ...` |

## Test changes

None.

## Not verified, open points

- CI: runs only after the first push.
- Linux, macOS, MSVC toolchain: not tested.
- Before S2: check that the `egui_plot` version matches `egui`.
