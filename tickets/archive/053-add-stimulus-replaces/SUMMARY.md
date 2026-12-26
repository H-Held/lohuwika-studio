# Summary 053

## Result

"Add stimulus" replaced the stimulus of a drive that already had one with
`constant 0`. Now the button is disabled for such a drive. The note `Drive
'<drive>' already has a stimulus; edit or remove it above` shows next to it
(also as hover text). A free drive is added as before.

## Decisions

- 2026-12-26: disable the button, not refuse after the click. Reason: the
  user sees at once why, and nothing can be changed by mistake. The click
  handler checks the same condition.

## Rejected approaches

- Ask before replacing: replacing with `constant 0` is never wanted; editing
  the existing stimulus is the way to change it.

## Tests

- crates/studio-app/tests/stimuli.rs: `add_stimulus_keeps_existing_stimulus`
  (R1: disabled, note, click changes nothing),
  `add_stimulus_for_free_drive` (R2 and R1 negative: free drive on a device
  without and with another stimulus, no note).
- Fails before: with the old condition the R1 test gave `assertion failed:
  add_stimulus_disabled(&s.harness, 2)`, `test result: FAILED. 11 passed;
  1 failed`.
- `cargo test --release -p lohuwika-studio --test stimuli`:
  `test result: ok. 12 passed; 0 failed`.
- `scripts/full-test.sh`: `full run: ok`, 578 passed, 0 failed, 13 ignored.
- CI run 51940216548 on the ticket branch: all jobs green (ubuntu, windows,
  macos, real engine, licences).

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

Patch (Z).

## Last complete PROGRESS.md

a51f8e7
