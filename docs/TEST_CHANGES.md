# Test changes

Every permitted change of an existing expectation, limit or golden file, and
every skip. Rule:
[WORKFLOW.md](WORKFLOW.md#test-manipulation-is-forbidden). Never remove rows.

| ID | Date | Test | Change | Evidence | Proof that it still detects errors | Commit | Skip removed by |
|---|---|---|---|---|---|---|---|
| TC-023-1 | 2026-12-11 | `studio-core/tests/library.rs` `save_errors_on_read_only_file_and_keeps_changes` | conditional skip: probe after making the file/folder read-only; writable (root) prints `skipped: file writable (root?)` and passes | root ignores permission bits (POSIX `CAP_DAC_OVERRIDE`); seen in Docker as root, studio#023 | normal user: product code changed to ignore the write error, test fails (local experiment, studio#023 C3) | ticket/023-root-read-only-tests | not planned: condition is root only, required by studio#023 R1 |
| TC-023-2 | 2026-12-11 | `studio-app/tests/library.rs` `part_editor_save_errors_on_read_only_file` | conditional skip: probe after making the file/folder read-only; writable (root) prints `skipped: file writable (root?)` and passes | root ignores permission bits (POSIX `CAP_DAC_OVERRIDE`); seen in Docker as root, studio#023 | normal user: product code changed to ignore the write error, test fails (local experiment, studio#023 C3) | ticket/023-root-read-only-tests | not planned: condition is root only, required by studio#023 R1 |
| TC-023-3 | 2026-12-11 | `studio-core/tests/project.rs` `readonly_parent_leaves_nothing`, `readonly_parent_removes_only_own_folders` | conditional skip: probe after making the file/folder read-only; writable (root) prints `skipped: file writable (root?)` and passes | root ignores permission bits (POSIX `CAP_DAC_OVERRIDE`); seen in Docker as root, studio#023 | normal user: assertions unchanged and run; skip only when the probe can write | ticket/023-root-read-only-tests | not planned: condition is root only, required by studio#023 R1 |
