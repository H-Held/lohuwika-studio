# 055 - Progress

Updated: 2026-12-26 11:45 UTC

## State

Review done (step 1). Findings below. Next: refactor of F1, F2, F4.

Scope: 048, 050, 049, 051, 053 and 046 (skipped by cleanup 047). Base
`6c0375a` (`dev` at lock time).

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `crates/studio-core/src/stimuli/mode.rs` `StimulusForm` `parse`, `gap`, `text` | duplication | number of positional `random` fields (3) in three places; `gap` (049) repeats which fields are positional; `text` filters empty fields in two branches | open |
| F2 | `crates/studio-core/src/stimuli/doc.rs` `set_tolerance`, `check_tolerance_form`, `array_of_tables` | duplication | `Error::ProjectFileForm { key: key.to_string() }` built four times (048 added two) | open |
| F3 | `crates/studio-core/src/stimuli/doc.rs` `set_tolerance` | dead code | after `check_tolerance_form` (048) the two `ok_or_else` refusals cannot happen | open |
| F4 | `crates/studio-core/src/stimuli/check.rs` `ProjectCheck::poll` | unclear structure | two arms set `result` and clear `running` (051) | open |
| F5 | `crates/studio-core/src/stimuli/doc.rs` `Sweep::values_text` | other | own TOML basic-string escaping | open |
| F6 | `crates/studio-core/src/stimuli/doc.rs` `values_text`, `list_words` | bug | candidate: a value with a line break and a `\` or `"` changes on an edit | open |
| F7 | `crates/studio-app/src/stimuli_panel.rs` `drafts` | bug | candidate: drafts (049) are not cleared on load, reload or device removal | open |
| F8 to F11 | `crates/studio-app/src/stimuli_panel.rs` | several | see SUMMARY later; file locked by 052 | open |

## Next step

Verify F6, refactor F1, F2, F4, run affected tests.

## Decisions and assumptions

- 2026-12-26: 009's `Affected areas` (whole crates) taken as the files its
  branch changes, as cleanups 034, 042 and 047.
- 2026-12-26: 052 is locked: `stimuli_panel.rs`, `crates/studio-app/tests/stimuli.rs`
  and `CHANGELOG.md` stay untouched (R5).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
