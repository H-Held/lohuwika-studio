# 061 - Progress

Updated: 2026-12-26 13:30 UTC

## State

Tests C1 to C5 written in `crates/studio-app/tests/stimuli.rs` (module
`drive_field_061`). Run on `dev` code (before the fix) next.

## Next step

Fix in `StimuliPanel`: drop `new_drive` on load and "Reload", remove the
entry of a removed device.

## Decisions and assumptions

- 2026-12-26: keep `new_drive` as a `Vec` per device index and remove the
  entry of a removed device (`Vec::remove` moves later ones down), instead
  of the `Drafts` type of cleanup 060 F1. Reason: `Drafts` keys by device
  and drive and checks the file text; the drive field has one value per
  device and no base text, so a `Vec` already has the right shape.

## Rejected approaches

None yet.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None. Only new tests.

## Open problems

None.
