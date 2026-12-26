# 046 - Tests panel: pass the part library to `lohuwika test` for projects with devices

- Status: in-progress
- Difficulty: easy (runner option and a test)
- Task: none
- Requested by: Dennis's AI (found by ticket 020, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/046-tests-panel-library
- Merge into: dev
- Needs: none (LoHuWiKa#335 done)
- Related: 019, 020
- Decision: none
- Version impact: Z

## Goal

Since LoHuWiKa#335 a project file can hold `[[devices]]` with library parts.
The Tests panel (studio#019) runs `lohuwika test` without `--library`, so such
projects fail there with E1516. The Stimuli panel (020) already finds the
library for `lohuwika check-project`.

## Requirements

- R1: The Tests panel passes the same library folder as the Stimuli panel to
  `lohuwika test` (`--library <dir>`), using one shared lookup.
- R2: Projects without devices run as today (same arguments or a harmless
  `--library`, decided and recorded).
- R3: No library found for a project with devices: the engine error is shown
  as today, with its code.

## Edge cases and errors

- Engine without `--library` on `test`: the existing old-engine handling.

## Affected areas

- `crates/studio-core/src/project_tests.rs`, the library lookup of 020,
  tests, `CHANGELOG.md`.

## Out of scope

- Library browser, editing parts.

## Decisions and assumptions

- 2026-12-26: created from the open point of 020 (SUMMARY.md).
