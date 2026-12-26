# 061 - Progress

Updated: 2026-12-26 13:40 UTC

## State

Fix done. `StimuliPanel`: `new_drive` cleared in `forget_edits` (load,
"Reload"); new private `device_removed` removes the entry of a removed
device and moves the drafts (057). Tests C1 to C5 in
`crates/studio-app/tests/stimuli.rs`, module `drive_field_061`.

## Next step

Full run under the shared lock, CI, merge.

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
| `cargo test --release --locked -p lohuwika-studio --test stimuli -- drive_field_061`, tests only, `dev` code | `test result: FAILED. 1 passed; 4 failed`; C1 `left: ["foo"]` `right: [""]`, C2 `left: ["x"]` `right: ["y"]`, C3 `left: ["x", "foo"]` `right: ["x", "y"]`, C4 `left: [""]` `right: ["bar"]`; C5 ok (as expected) |
| `cargo test --release --locked -p lohuwika-studio --lib --test stimuli`, with the fix | `ok. 5 passed`; `ok. 24 passed; 0 failed` |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |

## Test changes

None. Only new tests.

## Open problems

None.
