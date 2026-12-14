# crates

| Crate | Content |
|---|---|
| `studio-core` | State, actions, version check, projects, runs, settings, result reader and waveform logic, errors. No GUI code |
| `studio-app` | Program `mspice-studio`: window, menus, about dialog, project view with Run and Stop, waveform viewer (`eframe` with `wgpu`) |

```sh
cargo run --release --locked -p mspice-studio
```

## Runs

Studio runs a case with the `mspice` program as its own process:
`mspice run -o results/<case>-<UTC time>.csv --report json
results/<case>-<UTC time>.json cases/<case>` (report: studio#014,
[docs/CHECKS.md](../docs/CHECKS.md)). A case is a
netlist file in the project folder `cases/`. A result name that exists gets
`-2`, `-3`, ...; no result is overwritten. Stop ends the process at once and
removes the incomplete result. Closing the project or Studio stops a run.

Program: setting `mspice_path` (File > Settings, kept in
`studio-settings.toml` next to the recent-projects list), else the
environment variable `MSPICE_BIN`, else `mspice` in `PATH`.

Test helper `fake-engine` (in `studio-core`) stands in for `mspice` only to
test process handling. The equality test with the real program:

```sh
MSPICE_BIN=/path/to/mspice cargo test --release --locked -p studio-core --test run -- --ignored
```

| Code | Meaning |
|---|---|
| `STU001` | Invalid version text |
| `STU002` | MAJOR version is not supported |
| `STU003` | Action is not available |
| `STU004` | Program cannot start, exit code 1 |
| `STU030` | `mspice` program not found |
| `STU031` | Simulation failed (first line of the engine's error) |
| `STU032` | A simulation is already running |
| `STU033` | `mspice` program cannot be started |
| `STU034` | Case file not found |
