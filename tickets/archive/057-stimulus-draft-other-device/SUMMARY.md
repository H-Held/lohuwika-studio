# Summary 057

## Result

The draft forms of studio#049 (a stimulus form with an empty field before a
filled one) were kept per device index and drive for the whole session. So
after a device removal, "Reload" or another project, another device with the
same drive and text showed the old draft. Confirmed by test first.

Now in `StimuliPanel` (crates/studio-app/src/stimuli_panel.rs):

- `load` (open, other project) and "Reload" drop all drafts.
- Removal of a device drops its drafts; drafts of later devices move one
  index down, so they stay with their device.
- "Remove stimulus" drops the draft of that drive.

## Decisions

- 2026-12-26: keep the index key and move drafts on removal, instead of a
  key by device name. Reason: names can be empty or the same while typed;
  removal is the only edit that moves devices (add appends).

## Rejected approaches

- Drop all drafts on any removal: loses the half-typed form of another
  device (R2).

## Tests

- crates/studio-app/tests/stimuli.rs, panel alone in a harness:
  `draft_dropped_with_its_device` (R1), `draft_moves_with_its_device` (R1
  negative), `draft_dropped_on_reload_and_other_project` (R1),
  `draft_stays_while_other_fields_change` (R2).
- Fails before: on origin/dev `test result: FAILED. 1 passed; 3 failed`
  (R2 test passed, as expected).
- `cargo test --release -p lohuwika-studio --test stimuli`: `test result:
  ok. 17 passed; 0 failed`.
- `scripts/full-test.sh`: `full run: ok`, 588 passed, 0 failed, 13 ignored.
- CI run 51946051260 on the ticket branch: all jobs green (ubuntu, windows,
  macos, real engine, licences).

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

Patch (Z).

## Last complete PROGRESS.md

34433b8
