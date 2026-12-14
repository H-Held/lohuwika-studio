# LoHuWiKa Studio plan

LoHuWiKa Studio is the standalone graphical front end of
[LoHuWiKa](https://github.com/H-Held/lohuwika): set up and run simulations, look
at waveforms, edit and validate library parts, run project tests. It works
without KiCad. It also works without lohuwika-emu, then without firmware
simulation.

The KiCad fork lohuwika-eda (C++, wxWidgets, GPLv3) must not include or link
Studio code (Commons Clause), not even as a DLL. The fork starts Studio as a
**separate program**, or shows data in its own thin panel. See
[PRODUCT_PLAN.md](PRODUCT_PLAN.md) and LoHuWiKa
`docs/integration/KICAD_FORK.md`.

Backlog of this repository. Work runs through [tickets](../tickets/README.md),
for example `Task: S1`.

## Decisions

Language and GUI toolkit (D5) were decided by Henry on 2026-11-29. The rest are
proposals.

| Topic | Choice | Reason |
|---|---|---|
| Language | Rust | same language as the engine after the migration; one toolchain |
| GUI toolkit | `egui`/`eframe` (MIT/Apache-2.0), rendering through `wgpu`. `egui_plot` only from S2; first check that its version matches `egui` | immediate mode, fast, cross-platform, permissive licence; custom `wgpu` waveform renderer if `egui_plot` is too slow for long runs |
| Avoid | Qt (LGPL handling), Slint (GPL or commercial), Electron (size, speed) | licence or speed |
| Engine link | `lohuwika` CLI as its own process (`--progress=json`, `--threads`, stop by ending the process); JSON-RPC client for remote or long runs later. Engine code is never duplicated in Studio | Henry, 2026-12-03: progress, thread limit and stop need process control (studio#004) |
| lohuwika-emu link | own process; Studio reads the available targets from emu | licence boundary, no target-specific code in Studio |
| Platforms | Windows, Linux, macOS | |

## Features by stage

Allowed now: the Rust GUI base (studio#001). Feature work from S1 on waits for
the Rust takeover (LoHuWiKa#002). S0 stays open until the about box shows the
real engine and API versions and CI on GitHub is green.

| Stage | Content | Acceptance |
|---|---|---|
| S0 | Repository, CI (fmt, clippy, test on Windows/Linux/macOS), empty window with menu, about box showing engine and API version | CI green |
| S1 | Open a SPICE netlist or project sidecar file, run, progress bar, stop | Same results as `lohuwika run` (compared in a test) |
| S2 | Oscilloscope view: channels, time base, trigger, cursors, measurements, math, FFT, min/max decimation | 10 million points per channel pan and zoom at 60 fps on a mid-range PC |
| S3 | Library browser and part editor: form generated from the part schema, live validation with libcheck codes and hints, preview of curves, merge libraries | Every libcheck error code can be produced and is shown at the right field |
| S4 | Device and stimulus editor: off-board devices on connectors, stimulus modes (constant, steps, ramp, curve, sine, profile, random), sweeps and Monte Carlo setup | Round trip: edit, save sidecar, reload gives identical file |
| S5 | Test runner: project `[[tests]]`, results with links to the failing time in the scope | Matches `lohuwika test` output |
| S6 | Firmware in the loop: choose firmware per MCU, start lohuwika-emu endpoint, show UART console and pin events next to waveforms | Example ESP32 project runs end to end |
| S7 | Optional AI chat panel with selectable providers (same tool set as the MCP server in lohuwika-eda); watch mode for AI actions inside Studio (narration, step mode, undo), as in LoHuWiKa INT-13 | Works with no provider configured; key stored in the OS credential store; AI steps can be stopped and undone |

## Origin of requirements

Display parts of tasks whose computation lives in LoHuWiKa: limit violations
and traffic light (earlier V30a/V30b, LoHuWiKa ENG-15/ENG-16), parasitics
switch per net (V28, V40; LoHuWiKa INT-03, INT-07), progress and sweeps (V23;
LoHuWiKa ENG-18), test runner (LoHuWiKa INT-09).

## Versions

Follows LoHuWiKa `docs/VERSIONING.md`: SemVer releases, the README lists which
LoHuWiKa versions and API versions each Studio release supports. Studio refuses
a library format or API with an unknown MAJOR version with a clear message.

## Tests

Positive and negative tests for every feature; GUI logic is kept out of
widgets so it can be tested without a window; screenshot tests for the scope
view against reference images with a pixel tolerance.
