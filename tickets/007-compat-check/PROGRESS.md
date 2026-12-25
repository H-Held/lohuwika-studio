# 007 - Progress

Updated: 2026-12-25 23:55 UTC

## State

Code and tests done: `studio-core` `compat.rs`, `probe.rs`, `about.rs`,
`run.rs` (check before each run), `error.rs` (`STU060` to `STU063`), helpers
`fake-engine --version`, `fake-emu`; `studio-app` status bar, dialog,
Details, "Check again", Run disabled. Docs: README, TESTING, TEST_CHANGES,
CHANGELOG.

## Next step

Full test run, eval checks, merge.

## Decisions and assumptions

- 2026-12-25: `<found>` in the STU060/STU061 sentence is the found API or
  protocol range (C7: `LoHuWiKa engine 2.0 is not ...`). Program versions are
  in Details and the about box.
- 2026-12-25: older engine or emu: last sentence `Please update LoHuWiKa or
  install a matching LoHuWiKa Studio.` (edge case "older: update LoHuWiKa").
- 2026-12-25: emu is found through `LOHUWIKA_EMU_BIN`, then `PATH`. No settings
  field: a new key would change the settings struct used by other tests.
- 2026-12-25: `NotFound` engine does not block Run in the check; the runner
  still gives `STU030` as before. `Incompatible` and `Unknown` block.
- 2026-12-25: probes are synchronous (healthy program: milliseconds). Start
  and "Check again" probe both programs at once, so at most 5 s.
- 2026-12-25: no emu connection exists in Studio yet (studio#009).
  `CompatCheck::emu()` is ready for it; R3 "before each emu connection" is
  done there.
- 2026-12-25: probe tests hard-link the fake into `CARGO_TARGET_TMPDIR`; a
  copy gave ETXTBSY when another test forked at the same moment.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test probe` | ok. 14 passed; 0 failed; 1 ignored |
| `... --test probe needs_real_programs -- --ignored` (LoHuWiKa dev 2300731c, emu dev c7fd1e4) | ok. 1 passed |
| `cargo test --release --locked -p lohuwika-studio --test gui compat::` | ok. 5 passed |

## Test changes

TC-007-1: `tests/about.rs`, see `docs/TEST_CHANGES.md`.

## Open problems

None.
