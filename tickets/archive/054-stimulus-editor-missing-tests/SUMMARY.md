# Summary 054

## Result

13 new tests for paths of studio#020 that had no test (cleanup 047 F26).
No product code changed. No new test found a bug.

Module `missing_054` in `crates/studio-core/tests/stimuli.rs` (R1 to R4)
and `crates/studio-app/tests/stimuli.rs` (R5). Positive / negative:

- R1: `sweep_as_tables_is_added` / `sweep_in_other_form_is_not_changed`.
- R2: `utf8_project_file_is_read` / `unreadable_project_file_is_stu201`;
  `save_io_error_is_stu204_and_keeps_edit` and
  `cli_checker_missing_program_is_stu030` (both kinds each).
- R3: `reload_after_stu205_reads_the_file` (both),
  `project_libraries_finds_own_folder` / `project_libraries_needs_manifest`.
- R4: `steps_preview_starts_at_part_drive_default` /
  `steps_preview_without_part_drive_default`.
- R5: `add_stimulus_prefilled_with_first_free_drive` /
  `add_stimulus_empty_without_free_drive`.

## Decisions

- 2026-12-26: tests in a module `missing_054` at the end of both files.
  Reason: 056 and 057 changed the same files in parallel; the only conflict
  (057, end of the GUI file) kept both sides.
- 2026-12-26: `STU201` by a file that is not UTF-8. Reason: the same message
  on every OS. `STU204` by a read-only file, skipped as root like studio#023.

## Rejected approaches

- `STU204` by a file removed after reading: a lost file is closer to
  `STU205`; the read-only file is the case `save` checks first.

## Tests

- Every new test fails under a local mutation of the product code (not
  committed): e.g. `array_of_tables` replaces another form, `open` reads
  lossy UTF-8, no early write check in `save`, `NotFound` not `STU030`,
  `reload` does not read, `libraries/` without manifest accepted, drive name
  ignored, `add_sweep` does not push, own library first, no default, panel
  takes the last free drive or does not skip taken drives.
- `cargo test --release --locked -p studio-core --test stimuli`: `test
  result: ok. 52 passed; 0 failed; 2 ignored`.
- `cargo test --release --locked -p lohuwika-studio --test stimuli`: `test
  result: ok. 15 passed; 0 failed` (before the 057 merge).
- `scripts/full-test.sh -j 4` at 988618d: `full run: ok`, 601 passed, 0
  failed, 13 ignored.
- CI run 51947052137 at 988618d: all jobs green (ubuntu, windows, macos,
  real engine, licences).

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

None (tests only).

## Last complete PROGRESS.md

18463db
