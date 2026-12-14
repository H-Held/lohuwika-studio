# Test runner

Studio#019. Runs the `[[tests]]` of the project with `lohuwika test`, shows
PASS/FAIL, and opens the waveform at the failing time.

**Assumed interface.** `lohuwika test` (LoHuWiKa INT-09) does not exist on LoHuWiKa
`dev` (2026-12-14). Studio uses the interface below. When INT-09 fixes
another one, only `crates/studio-core/src/project_tests.rs` changes.

## Where the tests are

- Project file `<name>.lohuwika.toml` in the project folder, next to
  `studio-project.toml`. Same file as `lohuwika report` reads (LoHuWiKa#096).
- More than one `*.lohuwika.toml`: `STU190 ... several project files (...)`.
- Studio reads only `name` and the `probe` of each `expect` entry of every
  `[[tests]]`. Test format: LoHuWiKa `docs/integration/KICAD_FORK.md` section 8.

```toml
[[tests]]
name = "fan starts within 2 s"
run = { analysis = "tran", stop = "5 s" }
expect = [{ probe = "v(VBUS)", over = "0..5 s", min = "11.0 V", max = "12.6 V" }]
```

## Panel

- Menu bar button "Tests" opens the panel (left). Opening reads the project
  file again.
- Buttons "Run all" (reads the file again first), "Run selected", "Stop tests".
- No tests: text `No [[tests]] in this project`.
- Table `name | status | duration | failing check | value`. Status `not run`,
  `queued`, `running`, `pass` (green), `fail`, `error` (error colour),
  `stopped`.
- Click on a row selects it; Ctrl (Cmd) + click adds or removes it.
- Click on a `fail` row with a failure time: waveform panel opens the test's
  result CSV, cursor 1 at the failing time, view zoomed to 20 % of the run
  around it, only the probed signals on (failing probe and the test's
  `expect` probes; none found in the CSV: default signals). Other rows: no
  waveform.
- Another project or "Close project" stops the tests.

## Run

One process per test, one at a time:

```sh
lohuwika test <project file> --test <name> --json -o <project>/results/test-<name>-<UTC>.csv [--threads <n>]
```

- `--threads <n>`: only with `threads = <n>` (whole number from 1) in
  `studio-project.toml` (studio#006 owns this setting). No limit, `"auto"` or
  an invalid value: no `--threads`, the engine uses all cores.
- Exit 0 or 3: verdict from the JSON on stdout. Other exit codes: row
  `error`, text `exit code <n>: <last stderr line>`; the next test starts.
- Stop: the process is killed at once (as a run, studio#004); queued tests
  go back to `not run`.
- Result CSV kept for `pass` and `fail`; removed for `error` and `stopped`.

## Test report on stdout (assumed, version 1.0)

```json
{"test_report_version": "1.0",
 "tests": [
  {"name": "fan starts within 2 s", "status": "fail", "duration_ms": 812,
   "failure": {"check": "fan.speed min", "probe": "fan.speed",
               "value": 1210.0, "unit": "rpm", "time": 2.0}},
  {"name": "bus voltage", "status": "pass", "duration_ms": 640, "failure": null}
 ]}
```

- `status`: `pass`, `fail` or `error`; `message` (optional) for `error`.
- `failure.time` in s, `null` or missing when the check has no time.
- `duration_ms` missing: Studio shows its own wall time.
- MAJOR not 1: `STU192`. Unknown fields are ignored.

## Errors

| Code | Text |
|---|---|
| STU190 | `cannot read tests in <file>: <reason>` (TOML error, `test <n> has no name`, `test name '<x>' given twice`, `several project files (...)`) |
| STU191 | `output of lohuwika test cannot be read: <reason>`, shown in the row as `error STU191: ...` |
| STU192 | `test report version <v> not supported` |
