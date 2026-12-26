# 056 - Stimulus editor: a list sweep value with a line break and `\` or `"` changes on an edit

- Status: in-progress
- Difficulty: easy (round trip of one line of the form: bug)
- Task: none
- Requested by: Henry (standing order; found by cleanup studio#055)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/056-sweep-values-line-break
- Merge into: dev
- Needs: none
- Related: 050, 055
- Decision: none
- Version impact: patch (bug fix)

## Goal

`Sweep::values_text` (`crates/studio-core/src/stimuli/doc.rs`, studio#050)
quotes a value with a space and escapes only `\` and `"`. A line break or
another control character stays raw in the quotes. `list_words` then cannot
parse the quotes as a TOML basic string and keeps the raw text, so the
escapes stay doubled. Found by cleanup studio#055 (checked with a scratch
test on `dev` `6c0375a`):

- `"a\nb\\c"` in the file (value `a`, line break, `b\c`): read back as
  `a`, line break, `b\\c`.
- `"a\nb\"c"`: read back with `\"` instead of `"`.
- `"a b\u0001\\c"`: read back as `a b\u0001\\c`.

The panel writes the whole line again on any edit of the "values" field, so
such a value changes although the user edited another one.

## Requirements

- R1: `set_values_text(values_text())` gives the same values for every
  string, also with line breaks, tabs and other control characters.
- R2: Values without such characters: line and split as now (studio#050 R1,
  R2).
- Positive and negative test for every requirement.

## Affected areas

- `crates/studio-core/src/stimuli/doc.rs`, `crates/studio-core/tests/stimuli.rs`, `docs/STIMULI.md`, `CHANGELOG.md`.

## Out of scope

- Other findings of cleanup 055.
- The file format and the TOML the editor writes.

## Decisions and assumptions

- 2026-12-26: found by cleanup studio#055 ([report](../../docs/reviews/2026-12-26-055-cleanup.md)).
