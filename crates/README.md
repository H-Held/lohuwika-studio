# crates

| Crate | Content |
|---|---|
| `studio-core` | State, actions, version check, projects, runs, settings, result reader and waveform logic, errors. No GUI code |
| `studio-app` | Program `lohuwika-studio`: window, menus, about dialog, project view with Run and Stop, waveform viewer (`eframe` with `wgpu`) |

```sh
cargo run --release --locked -p lohuwika-studio
```

## Runs

Studio runs a case with the `lohuwika` program as its own process:
`lohuwika run -o results/<case>-<UTC time>.csv --report json
results/<case>-<UTC time>.json --threads <n|auto> --progress=json
--progress-interval 0.1 cases/<case>` (report: studio#014,
[docs/CHECKS.md](../docs/CHECKS.md)). A case is a
netlist file in the project folder `cases/`. A result name that exists gets
`-2`, `-3`, ...; no result is overwritten. Stop ends the process at once and
removes the incomplete result. Closing the project or Studio stops a run.
A case with a firmware setting also starts lohuwika-emu (studio#009,
`STU080` to `STU087`): [docs/FIRMWARE.md](../docs/FIRMWARE.md).

Program: setting `lohuwika_path` (File > Settings, kept in
`studio-settings.toml` next to the recent-projects list), else the
environment variable `LOHUWIKA_BIN`, else `lohuwika` in `PATH`.

Test helper `fake-engine` (in `studio-core`) stands in for `lohuwika` only to
test process handling. The equality test with the real program:

```sh
LOHUWIKA_BIN=/path/to/lohuwika cargo test --release --locked -p studio-core --test run -- --ignored
```

Progress (studio#005): standard error is read line by line. A JSON object
with the key `event` is a progress line (LoHuWiKa
`docs/integration/PROGRESS_JSON.md`); it moves the bar and the pattern and
cache lines of the run panel. Other lines are log text; the first one is the
`STU031` text. Lines over 64 KiB are dropped.

CPU cores (studio#006): the slider "CPU cores" in the run panel sets
`threads` in `studio-project.toml` (`"auto"` or a whole number from 1; missing
means Auto). Studio passes the value with `--threads` to every run; the engine
decides how many threads it really uses. A saved value above the cores of this
machine is used clamped; the file changes only when the slider moves.

```sh
LOHUWIKA_BIN=/path/to/lohuwika cargo test --release --locked -p studio-core --test threads -- --ignored
```

| Code | Meaning |
|---|---|
| `STU001` | Invalid version text |
| `STU002` | MAJOR version is not supported |
| `STU003` | Action is not available |
| `STU004` | Program cannot start, exit code 1 |
| `STU030` | `lohuwika` program not found |
| `STU031` | Simulation failed (first line of the engine's error) |
| `STU032` | A simulation is already running |
| `STU033` | `lohuwika` program cannot be started |
| `STU034` | Case file not found |
| `STU040` | The `lohuwika` program does not support `--progress=json` (before LoHuWiKa#019); no second try without it |
| `STU050` | The `lohuwika` program does not support `--threads` (before LoHuWiKa#008) |
| `STU051` | Invalid `threads` value in `studio-project.toml`; the project opens with Auto |
