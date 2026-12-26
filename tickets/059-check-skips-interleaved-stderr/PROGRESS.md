# Progress 059

- 2026-12-26: Cause in the recorded log of 056 (`full-run1`): stderr text of
  another test without its line break in front of `test <name> ... ok`.
- Fix: result lines are found by the listed names (`index`), anywhere in a
  line; the result word right after `... `, at the end of the line, or at
  the start of a later line. Names with spaces (doc tests) work.
- Tests: crates/studio-core/tests/check_skips.rs (Unix), recorded snippet
  tests/data/check-skips/interleaved-056.log. All 3 fail with the old script.
- Next: full run, CI, merge.
