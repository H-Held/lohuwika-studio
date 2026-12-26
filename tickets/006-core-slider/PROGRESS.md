# 006 - Progress

Updated: 2026-12-26 00:00 UTC

## State

Core part done and pushed (`threads` in `studio-project.toml`, runner passes
`--threads`, `STU050`, `STU051`). GUI slider and GUI tests written, being
tested. CHANGELOG, `crates/README.md`, `docs/TESTING.md` updated.

## Next step

GUI tests green, then full run under the machine lock, SUMMARY, archive, merge.

## Decisions and assumptions

- 2026-12-26: core count comes from a trait `CoreCount` (`SystemCores` uses
  `available_parallelism`), so GUI tests fix it at 8 or "unknown".
- 2026-12-26: the runner gets the value with `Runner::set_threads` (default
  no-op, like `set_engine_setting`), not as a new `RunRequest` field: a new
  field would change many existing tests that build `RunRequest` literals.
  The App sets it right before each start, so a change during a run applies
  to the next run.
- 2026-12-26: Auto removes the `threads` key (rd: "no key or auto"). Saving
  uses `toml_edit`, so other keys and comments stay.
- 2026-12-26: `STU050` only for exit code 2 and a stderr line with
  `unknown option` and `--threads` (real text: `lohuwika: error: unknown
  option '--threads'`). Other exit-2 errors stay `STU031`.
- 2026-12-26: core count unknown: slider Auto and 1, label
  `Auto (number of cores unknown)`; a saved value above 1 is clamped to 1 with
  the R4 text, "core" in singular for 1.
- 2026-12-26: `project_threads` (studio#019 stand-in) now parses with
  `Threads::from_value`. Same results as before; `lohuwika test` still gets
  no `--threads` (studio#019 scope).
- 2026-12-26: STU014 "shown once": the first save error stays as one label
  per project and is printed once to stderr; later errors add nothing.
- 2026-12-26: engine for C11: copy of the LoHuWiKa `dev` build at 72edbaf2
  (contains LoHuWiKa#008), outside the repository.

## Ideas

## Rejected approaches

- New `RunRequest` field `threads`: breaks existing struct literals in tests.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test -p studio-core --release --locked --test threads` | `test result: ok. 11 passed; 0 failed; 1 ignored` |
| `LOHUWIKA_BIN=<engine> cargo test -p studio-core --release --locked --test threads --test run -- --ignored` | `needs_engine_threads ... ok`, `needs_engine_equals_cli ... ok` |

## Test changes

None.

## Open problems
