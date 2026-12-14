# 002 - Summary

- Result: done. Projects with fixed folders and `studio-project.toml`
  (format 1.0), recent-projects list, start screen, name dialog, project tree,
  menu "File" with "New project", "Open project", "Close project". Errors
  `STU010` to `STU014`. S1 stays open.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: commit `bd70ab1`,
  `tickets/002-project-workspace/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-07 | `created` as TOML string `"YYYY-MM-DD"` | rd says only "UTC date"; simple to read |
| 2026-12-07 | `STU012` with reason = base text + ` : <reason>`, also for a broken file | rd text taken literally |
| 2026-12-07 | Name: Unicode letters and digits (`char::is_alphanumeric`); reserved names case-insensitive | rd says "letters, digits" |
| 2026-12-07 | Existing path that is a file: `STU011` | it is not an empty folder |
| 2026-12-07 | Recent file `<config>/lohuwika-studio/studio-recent.toml`, key `projects`; config folder from `APPDATA` / `~/Library/Application Support` / `XDG_CONFIG_HOME` or `~/.config` | no `dirs` crate (would add `option-ext`, MPL-2.0) |
| 2026-12-07 | "New project": folder dialog first, then a modal for the name | cancel in the dialog changes nothing (C15) |
| 2026-12-07 | Flow logic in `studio_core::Workspace`, trait `FolderDialog` in `studio-core`; `studio-app` has a `lib.rs` | R7, GUI tests need `App` |
| 2026-12-07 | `rfd` 0.18.0 with default features (XDG portal on Linux, no GTK) | MIT, no LGPL |
| 2026-12-07 | `pin-project-lite` 0.2.18 (yanked, already on `dev`) updated to 0.2.19 | `cargo deny check` failed on `dev` already |

## Rejected approaches

- `dirs` crate: extra MPL-2.0 dependency for three lines.
- egui-only folder picker: native dialog is what users expect; `rfd` passes
  `cargo deny`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (Linux, Rust 1.97.0, state after merging `origin/dev`) | 45 passed, 0 failed, 0 ignored |
| C1 to C13, C15: `cargo test -p <crate> --release --locked --test <file> <filter>` | each `ok`, 1 to 6 tests per filter |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo deny check` (0.22.2) | `advisories ok, bans ok, licenses ok, sources ok` |
| C14 manual (Linux, KDE, X11 and Wayland) | start screen with both buttons and recent list (one entry greyed `not found` with "Remove"), open from list shows tree with five folders, window close: exit code 0 |

New tests: `project` 17, `recent` 4, `workspace` 5, `gui` 7, unit tests for
the date conversion 2.

## Test changes

None.

## Not verified, open points

- Windows and macOS not run locally (CI runs them). Rust 1.100.0 of CI not run
  locally.
- C9 read-only folder: Unix permissions only. On Windows the test
  `readonly_parent_is_a_file` checks `STU014` with a file as parent.
- C14: project creation through the native folder dialog was not clicked by
  hand; GUI tests cover it with a fake dialog. Screenshots not committed.
