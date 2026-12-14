# 025 - Summary

- Result: done. Library panel follows the `lohuwika_path` setting: at start
  `LibraryPanel::with_lohuwika_path(settings.lohuwika_path)` (checker and start
  folder), after Save in File > Settings `set_lohuwika_path` (now called).
  Order unchanged from studio#018: `lohuwika_path`, then `LOHUWIKA_BIN`, then
  `PATH`.
- Base commit: `317605a` (`dev` at lock time).
- Version impact: Z
- Last complete progress: none (ticket done in one session, no `PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | New public `LibraryPanel::with_lohuwika_path`; `new(checker)` and `Default` stay | additive, no API break; tests keep injecting fakes with `set_checker` |
| 2026-12-14 | Save changes only the checker, not the folder field | R3 names the start value only; a typed or loaded folder must not jump |
| 2026-12-14 | GUI tests use studio-core bin `fake-libcheck` from `target/<profile>/`: searched in the folders above the test binary, then `CARGO_TARGET_DIR/<profile>`, then the workspace `target/<profile>` | eval setup; a bin of another package has no `CARGO_BIN_EXE_*`; `cargo test --workspace` (also CI) builds it. Test binary sits in `deps/` (Rust 1.97 here) or `build/lohuwika-studio/<hash>/out/` (Rust 1.100, CI); first version looked only one level up and failed on CI run 49288901587, all 3 OS. Missing: clear `setup:` panic with the searched paths |
| 2026-12-14 | Tests assert the setup (no `lohuwika-libcheck`, no LoHuWiKa `library/` in `LOHUWIKA_BIN`/`PATH`) instead of changing env vars | env vars are process-wide, tests run in parallel; a polluted machine fails loudly, never silently passes |
| 2026-12-14 | C4: settings file below a regular file | save fails also as root (no permission trick) |
| 2026-12-14 | Docs `docs/LIBRARY.md`: start folder and libcheck lookup name the setting | user text said "once File > Settings exists" |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: `library_checker_uses_saved_lohuwika_path` (finding `` E0033: `default` (-1) is outside the limits ``) |
| C2 | pass: `library_checker_without_lohuwika_path_errors` (STU181 text, part file unchanged) |
| C3 | pass: `library_checker_follows_settings_save` |
| C4 | pass: `library_checker_unchanged_when_settings_save_fails` (`error STU014: ` shown, settings unchanged, next part STU181) |
| C5 | pass: `library_folder_starts_next_to_lohuwika_path` |
| C6 | pass: `library_folder_empty_without_library_near_lohuwika_path` (`library/` without manifest) |

Fail before fix (product code of `src/` stashed): C1, C3, C5 fail; C2, C4,
C6 pass (negative, same behaviour before).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, Rust 1.97.0) | 270 passed, 1 failed, 2 ignored; failed = `waveform::speed_medium::waveform_redraw_20_signals_1e6_points` (median 39.6 ms, limit 16 ms) at load average 42 from other builds |
| same test alone, load average 11 (after the other builds) | `1 passed`, median 8.1 ms: timing flake under load, no waveform code changed here |
| `cargo test --release --locked -p lohuwika-studio --test library` | 19 passed, 0 failed |
| after the CI fix: `cargo test --workspace --release --locked --no-fail-fast` (Linux, Rust 1.97.0) | 270 passed, 1 failed (timing test, median 18.0 ms during a parallel Docker build), 2 ignored; timing test alone: `1 passed`, median 13.1 ms |
| after the CI fix: same in Docker `rust:1.100` on a copy without `CARGO_TARGET_DIR` (CI layout: `target/release/build/lohuwika-studio/<hash>/out/library-<hash>`) | 271 passed, 0 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`, 1.100.1) | first: `unwrap_used` in 2 new test helpers (file not `cfg(test)`); fixed, then clean, exit 0 |
| `cargo fmt --all --check` (1.97.0 and 1.100.1) | clean |

## Test changes

None. 6 new tests in `crates/studio-app/tests/library.rs`.

## Open points

- `waveform_redraw_20_signals_1e6_points` fails only under heavy load (as
  in 013); alone it passes.
- F13 of 024 (settings file read twice at start) stays.
- Archive move, board, `LOCK.md`: by the caller at merge.
