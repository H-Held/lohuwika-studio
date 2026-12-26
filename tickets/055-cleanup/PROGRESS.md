# 055 - Progress

Updated: 2026-12-26 12:05 UTC

## State

Updated 12:05 UTC. Review, refactor (F1, F2, F4) and report done. 15
findings: 3 fixed, 2 new tickets (056, 057), 10 kept. Full list:
`docs/reviews/2026-12-26-055-cleanup.md`. Next: full run under the shared
lock, then SUMMARY, archive, merge.

Scope: 048, 050, 049, 051, 053 and 046 (skipped by cleanup 047). Base
`6c0375a` (`dev` at lock time).

## Findings

File, kind and details: report table. Results:

- Fixed: F1 `stimuli/mode.rs` (duplication), F2 `stimuli/doc.rs`
  (duplication), F4 `stimuli/check.rs` (unclear structure).
- New ticket: F6 `stimuli/doc.rs` (bug, 056), F7 `stimuli_panel.rs` (bug, 057).
- Kept: F3 (dead code, stands for an `expect`), F5 (050 decision), F8 to F11
  (`stimuli_panel.rs` locked by 052), F12 (test code, R4), F13 to F15 (as
  047 F13, F11, F18).

## Next step

Full run (`scripts/full-test.sh -j 4`) under hold.sh, CI on the branch, merge.

## Decisions and assumptions

- 2026-12-26: 009's `Affected areas` (whole crates) taken as the files its
  branch changes, as cleanups 034, 042 and 047.
- 2026-12-26: 052 is locked: `stimuli_panel.rs`, `crates/studio-app/tests/stimuli.rs`
  and `CHANGELOG.md` stay untouched (R5).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --lib --test stimuli --test project_tests` (after F1, F2, F4) | 17, 39, 22 passed; 0 failed; 2 + 2 ignored |
| `cargo test --release --locked -p lohuwika-studio --test stimuli` | 12 passed; 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |
| scratch test (not committed) for F6 on `values_text` and `set_values_text` | `a\nb\\c` read back as `a\nb\\\\c`: bug, ticket 056 |

## Test changes

None.

## Open problems

None.
