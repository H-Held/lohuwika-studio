# 006 - Progress

Updated: 2026-12-26 00:00 UTC

## State

All requirements done. `origin/dev` e219226 merged (conflicts with 007 and
021 in `lib.rs`, `gui.rs`, `error.rs`, `run.rs`, `TESTING.md`: both sides
kept). Full run done; pictures regenerated with 8 cores fixed.

## Next step

SUMMARY, archive, merge into `dev`.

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
| `cargo test -p lohuwika-studio --release --locked --test gui threads::` | `test result: ok. 7 passed; 0 failed` |
| `cargo test --workspace --release --locked --no-fail-fast` (after merge 2e77c81) | 452 passed, 1 failed, 8 ignored; failed: `speed_slow::waveform_redraw_wall_time` (median 21.2 ms, load 15 on 8 cores) |
| same test alone, 20 tries in 10 min | failed at load 9 to 16, passed 7 of 7 in a row at load 4.6 to 8.7 |
| `cargo test --release --locked -p lohuwika-studio --test images` (after new pictures) | `test result: ok. 7 passed; 0 failed` |
| `LOHUWIKA_BIN=<engine> cargo test -p studio-core --release --locked --test threads --test run -- --ignored` | `needs_engine_threads ... ok`, `needs_engine_equals_cli ... ok` |

## Test changes

None.

## Open problems
