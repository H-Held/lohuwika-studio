# 025 - Library panel ignores the mspice_path setting - Eval

## Setup

Commands from `docs/TESTING.md`. Fake `mspice-libcheck` = test bin
`fake-libcheck` copied as `mspice-libcheck[.exe]` into a temp folder;
`MSPICE_BIN` and `PATH` without any `mspice-libcheck`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | settings file with `mspice_path` = temp folder, start app, open a part with `default = -1` | finding `E0033` at the field |
| C2 | R1 | negative | same without `mspice_path` | `error STU181: mspice-libcheck not found; set mspice_path in File > Settings`, part file unchanged |
| C3 | R2 | positive | start without setting, File > Settings, enter the temp folder, Save, open the part | finding `E0033` at the field |
| C4 | R2 | negative | Settings with an unwritable settings file, Save | `STU014` shown, next part still gives `STU181` |
| C5 | R3 | positive | `mspice_path` folder `<x>/bin` and `<x>/library/library.toml` | folder field shows `<x>/library` |
| C6 | R3 | negative | `mspice_path` folder without `library/` nearby | folder field empty |

## Required tests

- all

## Done when

- All checks and required tests pass.
