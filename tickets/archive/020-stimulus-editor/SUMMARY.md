# 020 - Summary

- Result: done. Panel "Stimuli" edits `[[devices]]` with their `stimulus`, `[[sweep]]` and
  `[tolerance]` of the project file (LoHuWiKa#335, format 1.0). All seven stimulus modes have
  forms and a preview. Field errors come from `lohuwika check-project --json`. Edits keep all
  other bytes. Errors `STU200` to `STU207`. Docs: [docs/STIMULI.md](../../../docs/STIMULI.md).
- Code: `crates/studio-core/src/stimuli/`, `crates/studio-app/src/stimuli_panel.rs`,
  `check-project` in `fake-engine`.
- Merged into: dev. Version impact: Y.
- Last complete progress: commit 604dae3 (`tickets/020-stimulus-editor/PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | first session stopped, lock kept | the sidecar format did not exist yet; LoHuWiKa#335 added it |
| 2026-12-26 | validation only by `lohuwika check-project --json`, problems placed by `key` | AGENTS.md: no validator logic in Studio |
| 2026-12-26 | check copy `.studio-check-<pid>-<n>.lohuwika.toml` next to the file, removed after; `tests_file` skips it | the engine resolves netlist, KiCad netlist and stimulus files relative to the project file |
| 2026-12-26 | Save only after a finished check of the current text without problems in `devices`, `sweep`, `tolerance`; E1500 never blocks | R4 keeps unknown keys; problems elsewhere are not the editor's |
| 2026-12-26 | preview drawn by Studio; random as mean ± sigma band; pwl/profile without unit conversion | display only; no engine command evaluates a stimulus without a run |
| 2026-12-26 | interference sources of LoHuWiKa#104 not offered | they are no `stimulus` mode in format 1.0 (netlist sources); R2 "when present" |
| 2026-12-26 | libraries: LoHuWiKa `library/` next to the programs, project `libraries/` with `library.toml` | same lookup as the library panel |
| 2026-12-26 | TOML type from the field text: number or boolean as such, else string | format 1.0 takes numbers and quantity strings |

## Rejected approaches

- Temporary folder with rewritten paths for the check: changes the checked content.
- Own rules for ranges or modes in Studio: duplicates the validator.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (after merge of `dev` 53ba85d) | 556 passed, 0 failed, 12 ignored (sum of all lines) |
| of these `-p studio-core --test stimuli` | 28 passed; 0 failed; 2 ignored |
| of these `-p lohuwika-studio --test stimuli` | 5 passed; 0 failed |
| `LOHUWIKA_BIN=... LOHUWIKA_REPO=... cargo test --release -p studio-core --test stimuli -- --ignored` (LoHuWiKa dev 0077e8a9) | 2 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean |

Eval: C1 `example_lists_all_devices`, `panel_lists_all_devices`; C2 `sine_preview_1khz_1v`,
`sine_preview_range`; C3 `field_error_disables_save`, `field_error_shown_and_save_disabled`,
`needs_engine_stimulus_field_errors`; C4 `sweep_entry_text`, `needs_engine_sweep_and_tolerance`;
C5 `unchanged_save_is_byte_identical`; C6 `unknown_keys_stay_after_save`; C7
`syntax_error_is_stu200_and_read_only`, `syntax_error_is_read_only`; C8
`cancelled_removal_keeps_device`, `cancelled_removal_keeps_device_and_file`; C9
`zero_step_sweep_disables_save`, `needs_engine_sweep_and_tolerance`.

## Test changes

None.

## Open points

- The Tests panel (studio#019) passes no `--library` to `lohuwika test`; projects with devices
  give E1516 there. Needs a ticket.
- While a check runs, `lohuwika` commands on the project folder (not on the file) see two
  project files. Studio passes the file itself.
- Tolerance of device parameters is refused by LoHuWiKa (E1545, LoHuWiKa#336); the form offers
  `param` and shows that error.
- No project file in the project: `STU207`; the editor does not create one.
- Not verified on Windows locally; CI only.
