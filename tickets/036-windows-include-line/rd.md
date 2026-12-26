# 036 - Windows: line of an included file is marked in the case

- Status: in-progress
- Difficulty: easy (one function, Windows paths)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#034)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/036-windows-include-line
- Merge into: dev
- Needs: none
- Related: 015, 034
- Decision: none
- Version impact: Z (bug fix)

## Goal

The netlist editor marks the case line that an engine message names. A
message about an included file must mark nothing (studio#015). On Windows the
check fails for absolute paths with a drive letter, so a wrong case line is
marked.

Found by cleanup studio#034 (finding F20).
`crates/studio-core/src/engine_messages.rs` `line_number` detects "another
file" with `message.split_once(':')`. For
`C:\p\lib\models.inc:4: error: bad (line 4)` it splits after `C`; the rest
does not start with a number, so the guard misses. `line_word` then returns
`Some(4)`.

## Requirements

- R1: `line_number(r"C:\p\lib\models.inc:4: error: bad (line 4)", Path::new(r"C:\p\cases\rc.cir"))`
  gives `None`.
- R2: messages of the case itself still give their line, also with a drive
  letter: `C:\p\cases\rc.cir:4: error: bad` gives `Some(4)`.
- R3: Unix paths unchanged (tests in `crates/studio-core/tests/case_doc.rs`).

## Edge cases and errors

- Message without a location, with `(line 4)`: `Some(4)` as today.
- `C:` alone (no number after the path): not another file.

## Affected areas

- `crates/studio-core/src/engine_messages.rs`, `crates/studio-core/tests/case_doc.rs`, `CHANGELOG.md`.

## Out of scope

- LoHuWiKa message format.

## Decisions and assumptions

- 2026-12-26: found in cleanup studio#034 by reading the code; not run on
  Windows (assumed from `split_once(':')`).
