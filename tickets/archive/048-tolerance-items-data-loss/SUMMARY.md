# Summary 048

## Result

A tolerance change in the stimulus editor deleted `[tolerance]` items that
were not an array of inline tables (`[[tolerance.items]]`, `items = {...}`,
a list with an entry that is no inline table). `ProjectDoc::set_tolerance`
now checks the form first. Another form: `STU206` at `tolerance.items`
(or `tolerance` when it is no table), and nothing is written, also not `n`,
`seed` or `wc`. Arrays of inline tables are edited as before.

## Decisions

- 2026-12-26: refuse, do not convert. Reason: same rule as for `devices` and
  `sweep` (docs/STIMULI.md); the file keeps the user's form.
- 2026-12-26: the check is in `ProjectDoc`, so every caller (panel, tests)
  gets it. No change in the panel: it already shows `try_edit` errors.

## Rejected approaches

- Rewrite `[[tolerance.items]]` as an inline array: changes bytes the user
  did not edit.

## Tests

- New in crates/studio-core/tests/stimuli.rs:
  `tolerance_items_in_other_forms_are_kept` (R1, R3; three forms; change,
  remove all, add),
  `tolerance_refusal_leaves_editor_unmodified` (R1 via `StimulusEditor`),
  `tolerance_inline_items_still_edited` (R2, negative: no refusal),
  `tolerance_not_a_table_is_refused` (negative, `tolerance = 5`).
- Fails before: the new tests on the code of origin/dev gave
  `test result: FAILED. 30 passed; 2 failed; 2 ignored` (the two R1 tests).
- `cargo test --release -p studio-core --test stimuli`:
  `test result: ok. 32 passed; 0 failed; 2 ignored`.
- `scripts/full-test.sh`: `full run: ok`, 564 passed, 0 failed, 13 ignored.
- CI run 51933193313 on the ticket branch: all jobs green (ubuntu, windows,
  macos, real engine, licences).

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

Patch (Z).

## Last complete PROGRESS.md

8adb7ff
