# 030 - CI red after the rename: clippy unwrap in fallback.rs

- Status: done
- Difficulty: easy (one test helper)
- Task: none
- Requested by: DennisPockrandt (CI of `dev` red since `31363a2`, 2026-12-14)
- Locked by: none
- Base: dev
- Branch: ticket/030-ci-red-after-rename
- Merge into: dev
- Needs: none
- Related: rename to LoHuWiKa (`4fcc03f` to `2d5187d`), 029
- Decision: none
- Version impact: none

## Goal

Lint step of all three test jobs fails on `dev` since `31363a2`:
`crates/studio-core/tests/fallback.rs:21` `unwrap()` in helper `touch`
(outside `#[test]`, workspace lint `unwrap_used = "deny"`). Every ticket
branch inherits it.

## Requirements

- R1: `touch` returns `std::io::Result<()>`; the tests unwrap it. Test
  logic and expectations unchanged.

## Out of scope

- Other rename work.
