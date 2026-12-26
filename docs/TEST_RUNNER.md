# Test runner

Studio#019. Runs the `[[tests]]` of the project with `lohuwika test`, shows
PASS/FAIL, and opens the waveform at the failing time.

**Interface: LoHuWiKa spec.** Command line, `[[tests]]` keys, test report
1.0, exit codes and engine errors are defined by LoHuWiKa, not here:
[docs/api/test.md](https://github.com/H-Held/lohuwika/blob/dev/docs/api/test.md)
(LoHuWiKa#141). This file only says what Studio does with it. Engine-facing
code: `crates/studio-core/src/project_tests.rs` only.

## Where the tests are

- Project file `<name>.lohuwika.toml` in the project folder, next to
  `studio-project.toml`; old ending `.mspice.toml` still found. <!-- alter-name-fallback -->
- More than one project file: `STU190 ... several project files (...)`, as
  `lohuwika test` (E1303).
- Studio reads only `name` and the `probe` of each `expect` entry of every
  `[[tests]]`. All other checks of the file are the engine's (E1440).

## Panel

- Menu bar button "Tests" opens the panel (left). Opening reads the project
  file again.
- Buttons "Run all" (reads the file again first), "Run selected", "Stop tests".
- No tests: text `No [[tests]] in this project`.
- Table `name | status | duration | failing check | value`. Status `not run`,
  `queued`, `running`, `pass` (green), `fail`, `error` (error colour),
  `stopped`.
- Click on a row selects it; Ctrl (Cmd) + click adds or removes it.
- Click on a `fail` row: waveform panel opens the test's result CSV, cursor 1
  at `failure.time`, view zoomed to 20 % of the run around it, only the
  probed signals on (failing probe and the test's `expect` probes). Other
  rows: no waveform.
- Another project or "Close project" stops the tests.

## Run

One process per test, one at a time:

```sh
lohuwika test <project file> --test <name> [--library <dir>]... --json -o <project>/results/test-<name>-<UTC>.csv
```

- `--library` (studio#046): the libraries of the stimulus editor
  ([STIMULI.md](STIMULI.md#check)), the LoHuWiKa `library/` next to the
  programs and the project folder `libraries/` with a `library.toml`. Devices
  of the project file need them. Passed whenever found, also for projects
  without devices (same verdicts, checked with LoHuWiKa `dev`). None found and
  the project has devices: row `exit code 1: ... error E1516: ...`.

- One call per test, not one for all: `-o` needs exactly one `--test`
  (E1443), and the waveform needs a CSV per test. Also Stop ends exactly one
  process, and a crash hits one test only.
- No `--threads`: `lohuwika test` has none yet (spec "Not yet",
  LoHuWiKa#008) and rejects it with exit 2. `threads = <n>` in
  `studio-project.toml` is read but not passed; tests use all cores.
- The JSON on stdout is read first, whatever the exit code (exit 1 with a
  test in `error` still has a valid report). Row `error` shows the engine
  `message` (for example `E1442 unknown probe ...`).
- No readable JSON: exit 0 or 3 gives row `error STU191: ...`; any other exit
  code (crash, project file error, command line error) gives
  `exit code <n>: <error line>`. Error line: last non-empty stderr line; for
  exit 2 the line before `Run 'lohuwika --help' for usage.`. The next test
  starts.
- Stop: the process is killed at once (as a run, studio#004); queued tests
  go back to `not run`.
- Result CSV kept for `pass` and `fail`; removed for `error` and `stopped`.

## Errors

| Code | Text |
|---|---|
| STU190 | `cannot read tests in <file>: <reason>` (TOML error, `test <n> has no name`, `test name '<x>' given twice`, `several project files (...)`) |
| STU191 | `output of lohuwika test cannot be read: <reason>`, shown in the row as `error STU191: ...` |
| STU192 | `test report version <v> not supported` (MAJOR not 1) |
