# Summary 059

## Result

`scripts/check-skips.sh --list` found result lines only as whole lines
`test <name> ... <result>`. In 056's first full run another test's stderr
(`error STU060: ...`, without its line break) stood in front of `test
compat::incompat_dialog_not_shown_for_missing_programs ... ok`, so the run
failed with `missing test in full run`.

Now the script looks for `test <name> ... ` of every listed name anywhere in
a line. The result word counts right after `... `, at the end of that line,
or at the start of a later line. Names with spaces (doc tests) work. A test
without a result word is still missing.

## Decisions

- 2026-12-26: match the listed names as plain text (`index`), not a regex
  for the name. Reason: doc test names have spaces, and a regex from the
  first `test ` of a line would take stderr text into the name.
- 2026-12-26: libtest prints `test <name> ... ` only when a test has ended
  (parallel runs), so a loose match of the result word cannot count a test
  that did not run.
- 2026-12-26: tests in `crates/studio-core/tests/check_skips.rs`, Unix only
  (bash and awk). Runs on Linux and macOS in CI and in every full run.

## Rejected approaches

- Capture test stderr separately: out of scope (rd.md).
## Tests

- `recorded_stderr_before_result_counts` (R1, R3): recorded snippet of the
  056 log, `tests/data/check-skips/interleaved-056.txt`.
- `mixed_result_lines_count` (R1): text after the result, between `... `
  and the result, result on a later line; ok, FAILED, ignored; doc test.
- `test_without_result_is_missing` (R2): not in the log, only in other
  text, no result word, longer name `x::a::c`, name in two binaries.
- Fails before: all 3 with the old script (`0 passed; 3 failed`).
- `scripts/full-test.sh` (after merging dev with 058): `full run: ok`, 605
  passed, 0 failed, 13 ignored.
- CI run 51949103783 red (ubuntu, macos): the recorded file was `*.log`,
  left out by .gitignore. Renamed to `.txt` (own new test, before merge).
- CI run 51950052883 on the ticket branch: all jobs green (ubuntu, windows,
  macos, real engine, licences).

## Test changes

None. Only new tests.

## Open points

None.

## Version impact

None (test tooling).

## Last complete PROGRESS.md

bfd1fd2
