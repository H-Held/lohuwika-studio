# 047 - Progress

Updated: 2026-12-26 10:00 UTC

## State

Review done: 29 findings, list in
[docs/reviews/2026-12-26-047-cleanup.md](../../docs/reviews/2026-12-26-047-cleanup.md)
(file, kind, result). 13 fixed (commits `core: cleanup 047 ...`,
`app: cleanup 047 ...`), 7 new tickets (048 to 054), 9 kept with reason.
`dev` with 045 merged in (`bb604d7`).

## Next step

Affected tests, then full run (`scripts/full-test.sh`) under the shared lock,
CI of the branch, merge.

## Decisions and assumptions

- 2026-12-26: files of locked tickets 009, 045, 046 skipped (R5). 009's
  `Affected areas` (whole crates) taken as the files its branch changes, as
  in cleanups 034 and 042.
- 2026-12-26: 045 merged during the review; its files (`live.rs`,
  `live_panel.rs`, app `tests/live.rs`) reviewed after the merge.
- 2026-12-26: bugs of the stimulus editor as 6 tickets (048 to 053), missing
  tests as one ticket (054). R3: no fix here.
- 2026-12-26: no CHANGELOG entry: impact none, and `CHANGELOG.md` is in the
  areas of 009 and 046.

## Rejected approaches

- One generic engine for live and report (F5): needs a new generic public type.
- Showing both panel errors (F17): GUI change.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None so far.

## Open problems
