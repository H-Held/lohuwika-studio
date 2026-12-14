# MSpice Studio

Graphical front end for the [MSpice](https://github.com/H-Held/MSpice)
circuit simulator: run simulations, inspect waveforms in an oscilloscope view,
edit and validate library parts, run project tests.

![MSpice Studio with a finished run of a 12 V to 5 V buck converter: project and result list, netlist editor, waveform viewer with output voltage, inductor current and two cursors](docs/img/waveform.png)

![Netlist editor of MSpice Studio: buck converter netlist with line numbers and SPICE colours for comments, directives, elements and values](docs/img/editor.png)

Pictures: `scripts/screenshots.sh`, see [docs/TESTING.md](docs/TESTING.md#pictures-in-docsimg).

> Status: early. Projects, and runs of a case with the `mspice` program
> (Run, Stop, result list), see [crates/](crates/README.md). Waveform
> viewer: [docs/WAVEFORMS.md](docs/WAVEFORMS.md). Check results (PASS/FAIL):
> [docs/CHECKS.md](docs/CHECKS.md). See [docs/PLAN.md](docs/PLAN.md).

## Import

Three buttons copy files into the open project. The source file is never
moved or changed; a taken name gets ` (2)`, ` (3)` before the extension.
Limit 256 MiB per file or library folder.

| Button | Accepted files | Project folder |
|---|---|---|
| Import KiCad files | `.kicad_sch`, `.kicad_pcb`, `.kicad_pro` | `kicad/` |
| Import library | `library.toml` (copies its whole folder), `.lib`, `.sub`, `.mod`, `.cir` | `libraries/` |
| Import simulation case | `.cir`, `.sp`, `.net`, `.spice`, `*.mspice.toml` | `cases/` |

KiCad files are stored only. Running needs a netlist case.

## Download and MSpice

Studio needs the MSpice simulator: download it from the
[MSpice releases](https://github.com/H-Held/MSpice/releases). Studio finds the
`mspice` program in this order: the setting `mspice_path` (File > Settings),
the environment variable `MSPICE_BIN`, then `PATH`.

Studio archives (`mspice-studio-<version>-<target>.tar.gz` or `.zip`) and
their `SHA256SUMS` come from `scripts/package.sh` (Linux) and
`scripts/package.ps1` (Windows); see the scripts for details.

## Licence

Apache License 2.0 with the Commons Clause condition, like MSpice: use and
modify it freely, also in companies, but do not sell it. Provided without
warranty; the authors accept no liability. See [LICENSE](LICENSE).

## Contributing

Positive and negative tests for every change, English, commits signed off
with `git commit -s`. See [AGENTS.md](AGENTS.md), [workflow](docs/WORKFLOW.md),
[product plan](docs/PRODUCT_PLAN.md), [tickets](tickets/README.md).

Outside contributors: pull request into `dev`. Team members with write access
and their AIs: tickets and direct merge into `dev`. Only Henry updates `main`.
