# 004 - Run a simulation case and stop it

- Status: done
- Difficulty: hard (child process control, result handling, equality with CLI)
- Task: S1 (part, S1 stays open)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/004-run-and-stop
- Merge into: dev
- Needs: studio#002 (project folders on `dev`)
- Related: studio#003 (supplies cases), studio#005, studio#006 (extend the run), LoHuWiKa#008
- Decision: none
- Version impact: Y

## Goal

Pick a case in the project, press "Run", see "running", press "Stop", find the
result in `results/`. Same numbers as `lohuwika run`. Studio holds no engine
logic.

## Requirements

- R1: `studio-core`: `Runner` trait with `start(RunRequest) -> RunHandle`,
  `stop()`, `poll() -> RunEvent`. Real implementation `CliRunner` starts the
  `lohuwika` program as a **separate process** (`lohuwika run -o <results file>
  <case>`). Studio never re-implements solver, parser or validation.
- R2: Program location: setting `lohuwika_path`, else `LOHUWIKA_BIN`, else `lohuwika`
  in `PATH`. Not found: `STU030`.
- R3: Result goes to `results/<case-name>-<UTC time>.csv` (CSV assumed, as
  `lohuwika run` writes). The run never overwrites an older result.
- R4: "Stop" ends the process and removes only the incomplete result file of
  this run. Older results stay. State `Stopped`, not `Failed`. Stop works also
  when the process hangs (kill after 2 s).
- R5: Exit code of `lohuwika` not 0: state `Failed`, exact stderr first line shown
  and `STU031` (see below). No result file is kept.
- R6: Only one run at a time. Second "Run" while running: `STU032`.
- R7: The GUI never blocks: run state is polled per frame, no sleeping on the
  UI thread.
- R8: Equality test: result of the GUI path equals `lohuwika run` output on the
  repository example netlist (byte-identical files).

## Edge cases and errors

- `STU030`: `cannot find the LoHuWiKa engine program 'lohuwika'. Set its path in Settings or the environment variable LOHUWIKA_BIN`
- `STU031`: `simulation failed: <first stderr line of lohuwika>`
- `STU032`: `a simulation is already running`
- `STU033`: `cannot start '<path>': <os reason>`
- Case file missing at start: `STU034` `case '<path>' not found`.
- Studio closed while running: process is stopped first, no orphan process.
- Engine returns nothing for 0 s: still "running" until exit; no timeout of
  its own.

## Affected areas

- `crates/studio-core/`: `run.rs`, `runner.rs`, `error.rs`, tests, small test
  helper program `fake-engine` (test only).
- `crates/studio-app/`: case list, Run and Stop buttons, state line.
- `README.md`, `CHANGELOG.md`.

## Out of scope

- Progress bar and pattern info (studio#005), core slider (studio#006),
  waveforms (S2), JSON-RPC and library-link mode.

## Decisions and assumptions

- 2026-12-03: Henry confirmed: Studio starts `lohuwika` as its own process.
  `docs/PLAN.md` updated.
- 2026-12-03: runs start `lohuwika` as process, not as Cargo dependency, because
  stop, progress and core limit are CLI features and keep Studio free of engine
  code (assumed). `docs/PLAN.md` engine link row names the crate for simple
  runs; record at merge if Henry wants the crate path instead.
- 2026-12-03: `fake-engine` is allowed only to test process handling (start,
  stop, hang, exit code). Equality and result content are checked with the real
  `lohuwika`.
