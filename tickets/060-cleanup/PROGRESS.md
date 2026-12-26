# 060 - Progress

Updated: 2026-12-26 13:20 UTC

## State

Review and refactor done. 13 findings: 4 fixed (F1, F2, F5, F6), 1 new
ticket (F3: 061), 8 kept with reason. Findings table (file, kind, result):
`docs/reviews/2026-12-26-060-cleanup.md`. Base commit: `78025af`.

## Next step

Full run under the shared lock, CI on the branch, then merge.

## Decisions and assumptions

- 2026-12-26: 009's `Affected areas` (whole crates) taken as the files its
  branch changes, as cleanups 034, 042, 047 and 055. Those files stay
  untouched (R5). So no CHANGELOG entry (impact none).
- 2026-12-26: F1 as a private type in `studio-app`, not in `studio-core`.
  Reason: 055 F11 was kept because a `studio-core` type is new public API;
  a private type needs none.
- 2026-12-26: F3 confirmed with a scratch GUI test (not committed): after
  removing device `a` with typed drive `foo`, device `b` showed `foo`.
- 2026-12-26: F7 (duplicate test) kept, no test change: one of its lines is
  not checked exactly the same elsewhere.
- 2026-12-26: no performance change: `scripts/check-skips.sh` takes 0.132 s
  (median of 5) on 059's full-run logs.

## Rejected approaches

- Fix F3 here: a bug fix changes behaviour (R3). Ticket 061.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --lib --test stimuli` (after F1, F2) | 5 passed; 19 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok; `advisories ok, bans ok, licenses ok, sources ok` |

## Test changes

None.

## Open problems

None.
