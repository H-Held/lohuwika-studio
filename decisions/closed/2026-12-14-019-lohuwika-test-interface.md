# 019: which `lohuwika test` interface does the test runner view use?

- Ticket: studio#019
- Asked: 2026-12-14, DennisPockrandt
- Status: closed

## Question

019 runs the project tests with `lohuwika test`. That command does not
exist yet: LoHuWiKa INT-09 (project sidecar file and `lohuwika test`) is
open, has no ticket and was missing from 019's Needs. 019 is built on
branch `ticket/019-test-runner-view` (all its checks pass against the
fake engine, 341 tests) against an assumed interface, written down in
`docs/TEST_RUNNER.md` on that branch:
`lohuwika test <file> --test <name> --json -o <csv> [--threads n]`, one
call per test, JSON result with verdict, failing check, value and time.
All engine-facing code sits in `crates/studio-core/src/project_tests.rs`
and the fake-engine.

## Options

| Option | Consequences |
|---|---|
| A: LoHuWiKa INT-09 takes `docs/TEST_RUNNER.md` as its CLI and JSON spec; new LoHuWiKa ticket for INT-09; 019 merges after it | Studio branch stays as is; one spec for both repos |
| B: LoHuWiKa defines its own interface in an INT-09 ticket; 019 adapts after | Studio changes in two places (project_tests.rs, fake-engine) |
| C: merge 019 now against the fake engine, adapt later | Studio dev has a view that fails with every real engine until INT-09 |

## Recommendation

A.

## Also to settle

- R4 (threads): without studio#006, 019 reads `threads = <n>` from
  `studio-project.toml` and passes `--threads` only when set; 006 R2 says
  "always pass `--threads`". 006 decides at its merge.

## Blocked

studio#019 (branch kept, lock removed).

## Can continue

Everything else.

## Answer

Henry, 2026-12-14: A, with changes.

- LoHuWiKa owns the spec from now on: LoHuWiKa#141, `docs/api/test.md` in
  LoHuWiKa. Studio's `docs/TEST_RUNNER.md` links to it when 019 merges.
- `lohuwika test` also runs all tests in one call (CLI and CI), with exit
  codes and a versioned JSON report (1.0 as in `TEST_RUNNER.md`, with
  `failure.time`).
- The `[[tests]]` keys of LoHuWiKa#141 are a fixed part of the later INT-09
  sidecar format. INT-09 may add keys, not change or remove them.
- 019 merges after LoHuWiKa#141 is on LoHuWiKa `dev`.
