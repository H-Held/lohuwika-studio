# 006 - CPU core slider, per project

- Status: in-progress
- Difficulty: medium (small GUI, project setting, passes one option; engine part is LoHuWiKa#008)
- Task: S1 (part, S1 stays open)
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/006-core-slider
- Merge into: dev
- Needs: none (done: studio#004 runner on `dev`; LoHuWiKa#008 `lohuwika run --threads <N|auto>`, `Settings::threads`)
- Related: studio#002 (project file), studio#005
- Decision: none
- Version impact: Y

## Goal

A slider for the number of CPU cores in the GUI. Default "Auto". The value is
saved per project and used for every run of that project.

## Requirements

- R1: `studio-core`: setting `threads` in `studio-project.toml`: `"auto"`
  (default, key absent means auto) or an integer `>= 1`. Saved when changed.
  Project format stays `1.x` (new optional key).
- R2: Runner passes `--threads <N|auto>` always (also for `auto`, so a changed
  engine default cannot surprise the user).
- R3: GUI slider: positions "Auto", `1` to the number of logical cores of this
  machine (`std::thread::available_parallelism()`; on failure only "Auto" and
  `1`). Label shows the chosen value and the available cores. Changing it
  during a run applies to the **next** run; the GUI says so.
- R4: A project value above the cores of this machine (project moved to a
  smaller computer): the slider shows the clamped value and the text "Saved
  value <n> is higher than the <m> cores here, using <m>." The file is not
  changed until the user moves the slider.
- R5: Studio does no thread work itself. The engine decides how many threads
  it really uses (LoHuWiKa#008).
- R6: Engine without `--threads` (exit code 2, text `unknown option`): `STU050`.

## Edge cases and errors

- `STU050`: `this LoHuWiKa engine does not support --threads. Update LoHuWiKa to a version with core control`
- Invalid value in the file (`0`, `-1`, `"abc"`, `1.5`): `STU051`
  `invalid threads value '<v>' in studio-project.toml: use "auto" or a whole number from 1`.
  Project opens with Auto, file is not changed.
- Slider value 0 cannot be reached.
- Project file read-only: setting is used for this session, `STU014` text
  shown once.

## Affected areas

- `crates/studio-core/`: `project.rs`, `runner.rs`, `error.rs`, tests.
- `crates/studio-app/`: slider in the run panel.
- `CHANGELOG.md`.

## Out of scope

- Threading in the engine (LoHuWiKa#008). Global default across projects.
- Showing how many threads were really used (needs stats output; later ticket).

## Decisions and assumptions

- 2026-12-03: stored per project, not per run (Henry allowed either; chosen:
  per project) (assumed).
- 2026-12-03: LoHuWiKa#008 also reads `threads` from the sidecar
  `<netlist stem>.lohuwika.toml` `[simulation]`. Studio keeps only its own
  `studio-project.toml` and always passes `--threads`, which wins over the
  sidecar. One source of truth in Studio, no sidecar writing.
