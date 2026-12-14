# 031 - Check results: cursor to the time of every measurement (report 1.1)

- Status: in-progress
- Difficulty: easy (read one field, drop the netlist lookup)
- Task: none
- Requested by: Henry (2026-12-14, follow-up of 014)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/031-checks-cursor-report-time
- Merge into: dev
- Needs: LoHuWiKa#142 (report 1.1 on LoHuWiKa `dev`, done)
- Related: 014 (C3 partial), LoHuWiKa#141 (`failure.time`)
- Decision: none
- Version impact: Z

## Goal

014 moves cursor 1 only for `find ... at=<t>` rows: report 1.0 had no
time, so Studio read `at` from the netlist. LoHuWiKa#142 adds `time` per
measurement (report 1.1): `find` = `at`, `max`/`min` = time of the
extreme, `trig/targ` = targ crossing, window functions `null`.

## Requirements

- R1: Report 1.1 accepted; 1.0 still read (no `time`: behaviour as today).
  Other versions: STU121 as today.
- R2: Click on a row with `time` a number moves cursor 1 to `time` (also
  trig/targ, max, min). Rows with `time` `null`: nothing moves, hover text
  says why.
- R3: With 1.1 the netlist lookup of `at=` is not used.
- R4: docs/CHECKS.md updated.

## Out of scope

- Engine changes.
