# 023 - Summary

- Result: done. Four read-only tests probe after setting the permission. File
  or folder still writable (root): print `skipped: file writable (root?)`,
  restore the permission, pass. Normal user: unchanged checks.
- Tests: `studio-core/tests/library.rs`
  `save_errors_on_read_only_file_and_keeps_changes`, `studio-app/tests/library.rs`
  `part_editor_save_errors_on_read_only_file`, `studio-core/tests/project.rs`
  `readonly_parent_leaves_nothing` and `readonly_parent_removes_only_own_folders`
  (found by the search for `set_readonly(true)` and `from_mode(0o5..)`).
- Merged into: `dev` (by the main session)
- Version impact: none (tests only; CHANGELOG entry marked `(Z)`)
- Product code: unchanged.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | File probe: `OpenOptions::new().append(true).open(file)` | Opens for writing without changing a byte; same check the OS does for the save |
| 2026-12-11 | Folder probe (project tests): create and remove `.studio-write-probe` | Only a real create shows if root ignores mode `0o555`; removed again, so the later "nothing left" checks stay valid |
| 2026-12-11 | Also the two `project.rs` tests | Ticket edge case: treat all `from_mode(0o5..)` tests the same; same root problem |
| 2026-12-11 | Recorded as Test-Change TC-023-1 to TC-023-3 | WORKFLOW counts every skip as test change |
| 2026-12-11 | No ticket to remove the skip | Skip is conditional (root only) and is requirement R1 of this ticket; as normal user the tests run in full |
| 2026-12-11 | Helper per test file, no shared test module | Test crates share no module yet; short functions are simpler than a new `tests/common` |

## Rejected approaches

- `#[ignore]` or checking `uid == 0`: needs `libc` or skips also when root
  cannot write (for example read-only mounts). The probe checks the real fact.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (normal user) | all pass: 91 passed, 1 ignored |
| C1: same in Docker `rust:1.100-slim-bookworm` as root (`id -u` = 0), `-- --nocapture` | all pass, 4 lines `skipped: file writable (root?)` |
| C3: normal user, `PartDoc::save` changed locally to ignore write errors | `save_errors_on_read_only_file_and_keeps_changes` and `part_editor_save_errors_on_read_only_file` FAILED; change reverted |

## Test changes

- TC-023-1: `save_errors_on_read_only_file_and_keeps_changes`, conditional skip.
- TC-023-2: `part_editor_save_errors_on_read_only_file`, conditional skip.
- TC-023-3: `readonly_parent_leaves_nothing`, `readonly_parent_removes_only_own_folders`, conditional skip.
- Rows in `docs/TEST_CHANGES.md`, entry on the board.

## Open points

None.
