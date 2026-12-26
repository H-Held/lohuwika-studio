# 034 - Progress

Updated: 2026-12-26 UTC

## State

Locked. Review started. Base commit: `e219226` (`dev` at lock time).

## Next step

Review the code of 008, 013, 014, 015, 019, 025, 026, 027, 028, 029, 030,
031, 033. Findings list below.

## Decisions and assumptions

- 2026-12-26: 007 and 021 were merged after 034 was created. They are not in
  scope; they count for the next cleanup.
- 2026-12-26: locked tickets 006, 009, 032. Their `Affected areas` and the
  files their branches change stay untouched (R5): `studio-core` `project.rs`,
  `run.rs`, `error.rs`, `lib.rs`, `workspace.rs`, `project_tests.rs`,
  `bin/fake-engine.rs`, `bin/fake-emu.rs`, `fake_version.rs`; `studio-app`
  `lib.rs` (run panel, case settings, messages), `tests/gui.rs`;
  `crates/studio-core/tests/`; `crates/README.md`, `CHANGELOG.md`,
  `docs/TESTING.md`, `.github/`.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
