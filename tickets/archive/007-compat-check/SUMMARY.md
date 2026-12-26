# 007 - Summary

Done 2026-12-26. Version impact: Y. Last complete `PROGRESS.md`: commit
4adecd0 on `ticket/007-compat-check`.

## Result

- `studio-core`: `compat.rs` (`Compat` table: engine API 0.1, emu protocol
  0 to 0; rule of `check_compat`, LoHuWiKa#020), `probe.rs` (`--version
  --json` as own process, 5 s limit, kill after it), errors `STU060` to
  `STU063` as full sentences plus ` (STU06x)`. `RunControl::with_check` probes
  the engine before each run; `Incompatible` and `Unknown` start nothing.
- `studio-app`: check at start, after new settings and on "Check again";
  dialog "Version check" with Details; status-bar messages; Run disabled while
  the engine is `Incompatible` or `Unknown`; about box shows real versions.
- Emu found through `LOHUWIKA_EMU_BIN`, then `PATH`. Test helpers
  `fake-engine --version`, `fake-emu` (`src/fake_version.rs`).
- README "Supported versions", TESTING, CHANGELOG; new `docs/img` pictures
  (status bar, about box with `LoHuWiKa engine: 0.1.0-dev (API 0.1)`).

## Decisions

- 2026-12-25: `<found>` in the STU060/STU061 sentence is the found API or
  protocol range, as C7 shows (`LoHuWiKa engine 2.0 is not ...`). Program
  versions are in Details and the about box.
- 2026-12-25: older program: last sentence `Please update LoHuWiKa or install
  a matching LoHuWiKa Studio.` (emu alike). Newer: the R4 sentence.
- 2026-12-25: no settings field for the emu path. Env and `PATH` cover
  "configured or found"; a new settings field changes a struct many tests
  build. Follow-up possible with studio#009.
- 2026-12-25: `NotFound` engine does not block in the check; the runner still
  gives `STU030` as before. Only `Incompatible` and `Unknown` block.
- 2026-12-25: probes are synchronous. A healthy program answers in
  milliseconds; start and "Check again" probe both programs at once, so the
  window waits at most 5 s for a hanging program.
- 2026-12-25: Studio has no emu connection yet. `CompatCheck::emu()` is the
  check studio#009 must call before each connection (R3).
- 2026-12-25: About box for `Unknown`: `version unknown`.

## Rejected approaches

- Copying the fake per probe test: ETXTBSY when another test forked at the
  same moment. Hard link into `CARGO_TARGET_TMPDIR` instead.
- Asynchronous probe thread in the GUI: more state for a case that only
  happens with a broken installation.

## Tests

| Command | Result |
|---|---|
| `flock ... cargo test -j 4 --workspace --release --locked` (all time classes; merge with dev 9d312df, later dev changes only `tickets/`) | 35 binaries: 400 passed, 0 failed, 6 ignored |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| C13: `... --test probe needs_real_programs -- --ignored`, LoHuWiKa dev 2300731c, emu dev c7fd1e4 | 1 passed |
| C13 negative: `LOHUWIKA_EMU_BIN` = `lohuwika` | FAILED as expected (`field 'protocol' is not an object`) |
| C15: real `App`, `LOHUWIKA_BIN` = fake engine API 2.0, software renderer | picture shows dialog, Details and status-bar message |

Eval C1 to C14, C16 to C18: `compat` (16 tests), `probe` (14 + 1 ignored),
`about` (6), `gui compat::` (5). C4 and C17 are `speed_medium` (5 s, 3 s).

## Test changes

TC-007-1: `tests/about.rs`, `about_lines` takes the probe states; exact
`LoHuWiKa engine: not connected` kept for `NotFound`. See
`docs/TEST_CHANGES.md`.

## Open points

- CI with the real programs runs C13 only by hand or via studio#032.
