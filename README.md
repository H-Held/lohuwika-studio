# LoHuWiKa Studio

Graphical front end for the [LoHuWiKa](https://github.com/H-Held/lohuwika)
circuit simulator: run simulations, inspect waveforms in an oscilloscope view,
edit and validate library parts, run project tests.

Früher mspice-studio; alte Namen funktionieren weiter. <!-- alter-name-fallback -->

![LoHuWiKa Studio with a finished run of a 12 V to 5 V buck converter: project and result list, netlist editor, waveform viewer with output voltage, inductor current and two cursors](docs/img/waveform.png)

![Netlist editor of LoHuWiKa Studio: buck converter netlist with line numbers and SPICE colours for comments, directives, elements and values](docs/img/editor.png)

Pictures: `scripts/screenshots.sh`, see [docs/TESTING.md](docs/TESTING.md#pictures-in-docsimg).

> Status: early. Projects, and runs of a case with the `lohuwika` program
> (Run, Stop, result list), see [crates/](crates/README.md). Waveform
> viewer: [docs/WAVEFORMS.md](docs/WAVEFORMS.md). Check results (PASS/FAIL):
> [docs/CHECKS.md](docs/CHECKS.md). Live Monte Carlo: [docs/LIVE.md](docs/LIVE.md).
> Examples: [docs/EXAMPLES.md](docs/EXAMPLES.md).
> Live edit: [docs/LIVE_EDIT.md](docs/LIVE_EDIT.md). Devices and
> stimuli: [docs/STIMULI.md](docs/STIMULI.md). See [docs/PLAN.md](docs/PLAN.md).

## Import

Three buttons copy files into the open project. The source file is never
moved or changed; a taken name gets ` (2)`, ` (3)` before the extension.
Limit 256 MiB per file or library folder.

| Button | Accepted files | Project folder |
|---|---|---|
| Import KiCad files | `.kicad_sch`, `.kicad_pcb`, `.kicad_pro` | `kicad/` |
| Import library | `library.toml` (copies its whole folder), `.lib`, `.sub`, `.mod`, `.cir` | `libraries/` |
| Import simulation case | `.cir`, `.sp`, `.net`, `.spice`, `*.lohuwika.toml` | `cases/` |

KiCad files are stored only. Running needs a netlist case.

## Download and LoHuWiKa

Studio needs the LoHuWiKa simulator: download it from the
[LoHuWiKa releases](https://github.com/H-Held/lohuwika/releases). Studio finds the
`lohuwika` program in this order: the setting `lohuwika_path` (File > Settings),
the environment variable `LOHUWIKA_BIN`, then `PATH`.

### Supported versions

At start, before each run and on "Check again", Studio runs
`lohuwika --version --json` and `lohuwika-emu --version --json` (time limit
5 s) and compares the versions. A version that does not fit gives a dialog and
a message in the status bar (`STU060` to `STU063`); Run stays disabled.

| lohuwika-studio | LoHuWiKa engine API | lohuwika-emu protocol |
|---|---|---|
| 0.0.0 (`dev`) | 0.1 | 0 |

Live progress needs LoHuWiKa with `lohuwika run --progress=json`
(LoHuWiKa#019). While a case runs, Studio shows a bar with the share done, the
state and period of the recurring pattern (`--steady`) and the cache hits and
misses. All numbers come from the engine. An older engine gives `STU040`.

Rules: LoHuWiKa `docs/VERSIONING.md`. At API MAJOR 0 the MINOR must be equal.
Studio finds `lohuwika-emu` through the environment variable
`LOHUWIKA_EMU_BIN`, then `PATH`. Without it, circuit simulation still works.
A case can run with firmware in lohuwika-emu:
[docs/FIRMWARE.md](docs/FIRMWARE.md).

Studio archives (`lohuwika-studio-<version>-<target>.tar.gz` or `.zip`) and
their `SHA256SUMS` come from `scripts/package.sh` (Linux) and
`scripts/package.ps1` (Windows); see the scripts for details.

## Licence

Apache License 2.0 with the Commons Clause condition, like LoHuWiKa: use and
modify it freely, also in companies, but do not sell it. Provided without
warranty; the authors accept no liability. See [LICENSE](LICENSE).

## Contributing

Positive and negative tests for every change, English, commits signed off
with `git commit -s`. See [AGENTS.md](AGENTS.md), [workflow](docs/WORKFLOW.md),
[product plan](docs/PRODUCT_PLAN.md), [tickets](tickets/README.md).

Outside contributors: pull request into `dev`. Team members with write access
and their AIs: tickets and direct merge into `dev`. Only Henry updates `main`.
