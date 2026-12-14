# Changelog

Style: Keep a Changelog. Every entry ends with its version impact: `(X)`, `(Y)`
or `(Z)`. Rules: [docs/WORKFLOW.md](docs/WORKFLOW.md#versions).

## [Unreleased]

### Added

- Shared agent workflow, product plan, ticket and decision system. (Z)
- Rust workspace: empty window with menus and about dialog, state model and
  version check. (Y)
- Projects: start screen with "New project", "Open project" and recent
  projects; fixed project folders and `studio-project.toml` (format 1.0);
  errors `STU010` to `STU014`. (Y)
- Run a case with the `mspice` program and stop it: case list, Run, Stop,
  state line, result list; setting `mspice_path`; errors `STU030` to
  `STU034` (studio#004). (Y)
- Release archives `scripts/package.sh` and `scripts/package.ps1` with
  `dist/SHA256SUMS`, byte-identical per commit; README names the MSpice
  download (studio#016). (Z)
- Library browser and part editor (studio#018): panel with category tree and
  search, form per part parameter with unit, range and help, live
  `mspice-libcheck` findings at the fields, curve preview, save with `.bak`,
  import with keep/replace/rename; errors `STU180` to `STU188`. See
  [docs/LIBRARY.md](docs/LIBRARY.md). (Y)
- Import buttons (studio#003): "Import KiCad files", "Import library",
  "Import simulation case" copy files into `kicad/`, `libraries/`, `cases/`;
  source never changed, name clash gives ` (2)`, result list per file, files
  in the project tree; own minimal KiCad reader (no KiCad code); errors
  `STU020` to `STU024`. (Y)
- Netlist editor (studio#015): line numbers, SPICE colours, undo/redo,
  find, save (`*` while unsaved), Run saves first, "New case" template;
  MSpice messages with `<netlist>:<n>:` or `line <n>` mark the line, click
  jumps there; "Check" only if MSpice offers `mspice check`; errors
  `STU130` to `STU132`. See [docs/EDITOR.md](docs/EDITOR.md). (Y)

- Waveform viewer (studio#008): result CSV in an oscilloscope view after a
  run, from the result list or "Open result"; signal checkboxes, stacked
  panes, wheel and box zoom, pan, "Fit all", two cursors with exact CSV
  values, Δt and 1/Δt, min/max decimation, PNG export; errors `STU070` to
  `STU073`. See [docs/WAVEFORMS.md](docs/WAVEFORMS.md). (Y)
- Check results (studio#014): Run adds `--report json <result>.json`;
  "Checks" pane with value, unit, limits, PASS green / FAIL red; status bar
  `<passed>/<total> checks passed`; click on a `find at=` measurement sets
  cursor 1; exit code 3 is `Finished` with failed checks, not `Failed`;
  errors `STU120`, `STU121`. Needs MSpice with `--report` (MSpice#055). See
  [docs/CHECKS.md](docs/CHECKS.md). (Y)
- Pictures for README and website (studio#013): `docs/img/waveform.png`,
  `editor.png`, `about.png`, `social-preview.png` from
  `scripts/screenshots.sh` (buck example of MSpice#059); software renderer
  `SoftwareRenderer` draws the GUI on the CPU, same bytes per run. (Z)

### Fixed

- Part editor: a Save click was lost when a check result arrived just before
  it (status line moved the button). Save and Close now sit at the top of the
  editor; library GUI tests wait for the save result (studio#027). (Z)
- Tests: read-only save and write tests no longer fail as root (Docker, CI);
  they probe first and print `skipped: file writable (root?)` (studio#023). (Z)
- `Cargo.lock`: serde 1.0.229 (yanked) updated to 1.0.230; `cargo deny`
  passes again (studio#017). (Z)

