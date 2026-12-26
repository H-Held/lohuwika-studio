# 046 - Progress

Updated: 2026-12-26 08:40 UTC

## State

Code, tests and docs done. Next: full run (`scripts/full-test.sh`), merge.

## Decisions and assumptions

- 2026-12-26: `lohuwika test --library <dir>` exists on LoHuWiKa `dev` (a80c5cf,
  `docs/api/test.md`, repeatable). Studio passes the libraries of `project_libraries`
  (studio#020) through `TestEngine::libraries`; `CliTestEngine` uses its own setting,
  `LOHUWIKA_BIN` and `PATH`, fakes give none.
- 2026-12-26: R2: passed whenever found, also without devices. Reason: a netlist can use library
  parts without `[[devices]]`; checked with the real engine: `rc.lohuwika.toml` gives the same
  verdict and a byte-identical CSV with and without `--library`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release -p studio-core --test project_tests` | 22 passed; 0 failed; 2 ignored |
| same, `project_library_is_passed_to_test` with the old empty library list | FAILED (row `Error`): fails before |
| `LOHUWIKA_BIN=... LOHUWIKA_REPO=... cargo test --release --locked -p studio-core --tests -- --ignored --skip needs_real_programs` | 12 passed, 0 failed |

## Test changes

None. `args_of_one_test` got `libraries: Vec::new()` in its request literal (new struct field);
its expected arguments are unchanged.

## Open problems
