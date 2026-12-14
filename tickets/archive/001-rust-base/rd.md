# 001 - Rust GUI base

- Status: done
- Difficulty: medium (GUI toolkit, licences, small state model)
- Task: S0 (part, S0 stays open)
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/001-rust-base
- Merge into: dev
- Needs: none
- Related: none
- Decision: none (Henry, 2026-11-29)
- Version impact: Y

## Goal

Window that starts, with a menu and an about dialog. Logic can be tested without
a window.

## Requirements

- R1: `crates/studio-core`: the actions "About", "Close about" and "Quit" change
  the state. An action that is not available gives `STU003` and leaves the
  state unchanged. "About" is available only while the dialog is closed, "Close
  about" only while it is open.
- R2: Version check for `MAJOR.MINOR`. Same MAJOR as supported: accepted. Invalid
  text: `STU001`. Other MAJOR: `STU002` with both versions. The caller passes
  the supported MAJOR. No invented engine or API version.
- R3: The about dialog shows the Studio version and exactly
  "LoHuWiKa engine: not connected".
- R4: `crates/studio-app` (`lohuwika-studio`): `eframe` with `wgpu`. Window title
  "LoHuWiKa Studio", menus "File" ("Quit") and "Help" ("About"). It starts and
  closes cleanly. A start error goes to stderr as `STU004`, exit code 1.
- R5: `cargo deny check` passes. Only one licence exception: package
  `epaint_default_fonts` (OFL-1.1, Ubuntu-font-1.0). Without it the check fails.
- R6: Format, lints and tests pass. CI runs them on Windows, Linux and macOS,
  and `cargo deny check` once, all with fixed versions.

## Edge cases and errors

- Version text with sign, spaces, leading zeros, missing or extra parts, or a
  number over 4294967295: `STU001`.
- After "Quit" no action is available.

## Affected areas

- `Cargo.toml`, `Cargo.lock`, `deny.toml`, `THIRD_PARTY.md`, `crates/`,
  `.github/workflows/rust.yml`, `README.md`.

## Out of scope

- Connection to LoHuWiKa or emu, `egui_plot` (only from S2), clipboard, `main`.

## Decisions and assumptions

- 2026-11-29: eframe feature `clipboard` is off. It is not needed yet. It would
  bring `clipboard-win` and `error-code` (both BSL-1.0). `error-code` needs
  Henry's decision first.
- 2026-11-29: crate version `0.0.0`, because Henry decides the first release.
