# 048 - Stimulus editor: a tolerance edit deletes `[[tolerance.items]]` written as array of tables

- Status: in-progress
- Difficulty: medium (user data (project file) is lost: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#047)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/048-tolerance-items-data-loss
- Merge into: dev
- Needs: none
- Related: 020, 047
- Decision: none
- Version impact: patch (bug fix)

## Goal

`ProjectDoc::tolerance` (`crates/studio-core/src/stimuli/doc.rs`) reads only
`items = [ { ... }, ... ]`, an array of inline tables. `set_tolerance` then
writes `items` to match what it read. Found by cleanup studio#047.

- `[[tolerance.items]]` (array of tables) or `items = { ... }`: the panel shows
  no items; a change of runs, seed or worst case removes all items.
- `items = ["x", { type = "r", percent = 1 }]`: the real item is shown as
  index 0; a change removes it (truncate) and skips the write into `"x"`.
- Another form of `items`: `n`, `seed`, `wc` are already written before
  `STU206` comes, so the change is half applied although it is refused.

## Requirements

- R1: `[tolerance] items` in a form the editor does not write (array of tables, inline table, an entry that is no inline table): every tolerance change is refused with `STU206` at `tolerance.items` (as for `devices` and `sweep`, docs/STIMULI.md), and the file text stays byte for byte the same.
- R2: `items` as an array of inline tables: behaviour unchanged (existing tests pass).
- R3: A refused change writes nothing, also not `n`, `seed` or `wc`.
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-core/src/stimuli/doc.rs`, `crates/studio-core/tests/stimuli.rs`, `docs/STIMULI.md`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 047 (own tickets 048 to 054).
- Error codes and messages that exist now.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#047 ([report](../../docs/reviews/2026-12-26-047-cleanup.md)).
