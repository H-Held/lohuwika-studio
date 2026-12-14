# Third-party components

Direct packages and all packages with a licence exception. Full list with exact
versions: [Cargo.lock](Cargo.lock). Allowed licences: [deny.toml](deny.toml).

| Component | Version | Licence | Why |
|---|---|---|---|
| `eframe` (with `egui`, `wgpu`) | 0.37.0 | MIT OR Apache-2.0 | Window, GUI, rendering |
| `epaint_default_fonts` (through `egui`) | 0.37.0 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | Fonts built into the program. Licence exception: Henry, 2026-11-29 |
| `rfd` | 0.18.0 | MIT | Native folder dialog (Linux: XDG desktop portal, no GTK) |
| `toml` | 1.2.3 | MIT OR Apache-2.0 | Reads and writes `studio-project.toml` and `studio-recent.toml` |
| `toml_edit` | 0.25.21 | MIT OR Apache-2.0 | Part editor: changes values in part files, keeps layout and comments (studio#018) |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | Reads the JSON report of `lohuwika-libcheck` (studio#018) |
| `png` | 0.18.1 | MIT OR Apache-2.0 | PNG export of the waveform view (studio#008); was already in the build through `eframe` |
| `egui_kittest` (tests only) | 0.37.0 | MIT OR Apache-2.0 | GUI tests without a window |
| `tempfile` (tests only) | 3.27.0 | MIT OR Apache-2.0 | Temporary folders in tests |
| `cpu-time` (tests only) | 1.0.0 | MIT OR Apache-2.0 (`MIT/Apache-2.0`) | CPU time of the drawing thread in the redraw test (studio#029): Linux and macOS `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`, Windows `GetThreadTimes`. Workspace forbids `unsafe`, std has no thread CPU time. Pulls `winapi` 0.3.9 and `winapi-*-pc-windows-gnu` 0.4.0 (Windows only, MIT OR Apache-2.0). `cargo deny check`: ok |

- **KiCad (studio#003):** no KiCad code, no KiCad grammar text and no KiCad
  test files are included. The check of imported KiCad files
  (`crates/studio-core/src/kicad_sexpr.rs`) is our own minimal reader
  (balanced brackets, first token, `version`, title); `.kicad_pro` is read with
  `serde_json`. No GPL, LGPL or AGPL crate; Studio never links KiCad. Test
  `crates/studio-core/tests/licence.rs` guards the GPL rule from `cargo metadata`.
- **Releases:** ship the licence texts and notices of all included packages,
  also for the fonts (OFL-1.1, Ubuntu-font-1.0).
- **MPL-2.0:** only unmodified packages.
- **Clipboard:** the `eframe` feature `clipboard` is off. On Windows it adds
  `clipboard-win` and `error-code`, both BSL-1.0. Henry approved the exception
  for `clipboard-win` on 2026-11-29. `error-code` needs his decision before the
  feature is turned on.
