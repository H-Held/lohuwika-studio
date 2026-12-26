# 022 - Progress

Updated: 2026-12-26 04:10 UTC

## State

Started. R3 and the attach to `lohuwika live` moved to studio#041 (blocked on LoHuWiKa#113).

## Next step

Full run, then merge. Code, tests, docs and pictures are done.

## Decisions and assumptions

- 2026-12-26: R3 and the attach to `lohuwika live` moved to studio#041. Reason: LoHuWiKa#113 is not on LoHuWiKa `dev`.
- 2026-12-26: R5 works on an optional `board_rev` key of any line. LoHuWiKa#112 lines have none; they are always shown.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test live` | 18 passed; 0 failed; 1 ignored |
| same with `LOHUWIKA_BIN` (LoHuWiKa `dev` build) `-- --ignored` | 1 passed; 0 failed |
| `cargo test --release --locked -p lohuwika-studio --test live` | 7 passed; 0 failed (frames: CPU max 2.2 ms) |

## Test changes

None.

## Open problems

None.
