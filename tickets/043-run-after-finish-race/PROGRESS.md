# 043 - Progress

Updated: 2026-12-26 07:00 UTC

## State

Base commit: `2ef3317` (`dev` at lock time). Fix of the three tests written;
reproduction and mutation checks next.

## Next step

Forced reproduction (delay between `start` and the first `poll`) before and
after the fix; mutation checks (R2); load runs (C1, C3); full run.

## Decisions and assumptions

- 2026-12-26: fix in the tests only, no new fake command. Reason:
  `fake-engine.rs` is changed by the locked 009; a deterministic check needs
  no gate command.
- 2026-12-26: every changed expectation is a test change (TC-043-1 to 3),
  also where only the moment of the `Running` check moves. Reason: an
  assertion is removed or replaced.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

- TC-043-1 `run::run_after_finish`, TC-043-2 `run::fake_runs_ok` and new
  `run::running_while_engine_runs`, TC-043-3 `progress::new_engine_no_error`.
  Details follow.

## Open problems

None.
