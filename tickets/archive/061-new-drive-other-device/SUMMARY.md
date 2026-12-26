# Summary 061

## Result

The "drive" field of "Add stimulus" (`StimuliPanel::new_drive`) was kept
per device index and only resized. After a device removal, "Reload" or
another project, a device showed the text of another device, also the
pre-filled drive of another part (studio#054 R5). Found by cleanup 060 (F3).

Now in `crates/studio-app/src/stimuli_panel.rs`:

- `forget_edits` (load, other project, "Reload") also clears `new_drive`.
  The fields are then pre-filled again for their own part.
- New private `device_removed`: removes the entry of the removed device
  (later ones move one index down) and moves the drafts (057).

## Decisions

- 2026-12-26: keep `new_drive` as a `Vec` per device index, not the
  `Drafts` type of cleanup 060 F1. Reason: `Drafts` keys by device and drive
  and checks the file text; the drive field has one value per device and no
  base text, so `Vec::remove` already moves later devices down.
- 2026-12-26: tests use the panel harness of 057 with their own two-part
  library (parts `p_one`, `p_two`), so C2 sees a drive of the wrong part.

## Rejected approaches

- Key by device name: names can be empty or the same while typed (as 057).

## Tests

Module `drive_field_061` in `crates/studio-app/tests/stimuli.rs`:
`typed_drive_dropped_with_its_device` (C1, R1 negative),
`prefilled_drive_of_own_part_after_removal` (C2, R1 negative),
`typed_drive_dropped_on_reload_and_other_project` (C3, R1 negative),
`typed_drive_moves_with_its_device` (C4, R2 positive),
`typed_drive_stays_while_other_fields_change` (C5, R2 positive).

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test stimuli -- drive_field_061`, tests only, `dev` code (`7a0d25d`) | `test result: FAILED. 1 passed; 4 failed`; C1 `left: ["foo"]` `right: [""]`, C2 `left: ["x"]` `right: ["y"]`, C3 `left: ["x", "foo"]` `right: ["x", "y"]`, C4 `left: [""]` `right: ["bar"]`; C5 ok (as expected) |
| `cargo test --release --locked -p lohuwika-studio --lib --test stimuli`, with the fix (required test) | `ok. 5 passed`; `ok. 24 passed; 0 failed` |
| `scripts/full-test.sh -j 4` (`f02d8e3`, shared lock) | `full run: ok`; step 1: 42 binaries, 608 passed, 0 failed, 13 ignored; step 2: both wall-time tests ok; step 3: 623 listed tests, none missing |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| GitHub Actions `rust` on the branch | all 5 jobs green at `f02d8e3` (run 51954740758): Linux, macOS, Windows, real engine, dependencies |

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

Z (bug fix). CHANGELOG: Fixed.

## Last complete PROGRESS.md

f02d8e3
