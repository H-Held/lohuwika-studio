# Changelog

Style: Keep a Changelog. Every entry ends with its version impact: `(X)`, `(Y)`
or `(Z)`. Rules: [docs/WORKFLOW.md](docs/WORKFLOW.md#versions).

## [Unreleased]

### Added

- Examples (studio#011): Help → Examples lists the examples shipped with
  LoHuWiKa and opens one as a project copy. "ESP32-S3 demo" also gets the
  firmware of the lohuwika-emu package: one click on Run shows the LED curve,
  the pins and the UART lines. Errors `STU100` to `STU102`. The UART console
  says `no UART data` for a run without bytes. See
  [docs/EXAMPLES.md](docs/EXAMPLES.md). (Y)

- Pin and UART view (studio#010): after a run with firmware the waveform panel
  shows one digital row per pin (edges, PWM with dead time, pulses) on the
  time axis of the curves, the level of each pin at the cursors, and a UART
  console with text or hex; a click on a line sets the cursor. Errors `STU090`
  to `STU092`. See [docs/WAVEFORMS.md](docs/WAVEFORMS.md#pins-and-uart). (Y)

- Firmware co-simulation (studio#009): case setting firmware file, emu target
  (from `lohuwika-emu list-targets`) and pin map in `studio-project.toml`;
  Run starts `lohuwika-emu serve`, waits up to 5 s for `listening on`, writes
  the cosim file next to the result and runs `lohuwika run --cosim --events`;
  emu killed 2 s after the run end; state `Partial` keeps the result when the
  firmware stops; errors `STU080` to `STU087`
  ([docs/FIRMWARE.md](docs/FIRMWARE.md)). Waveform reader skips the line
  `# stopped at <t> s`. (Y)

- Live edit (studio#012): panel "Live edit" runs the selected case with
  `lohuwika session`; sliders for R, C, L and constant sources change the
  value while the curve grows; pause, speed 1 ms to 1 s per second, step;
  errors `STU110` and `STU111`. Needs LoHuWiKa with `lohuwika session`
  (LoHuWiKa#074). See [docs/LIVE_EDIT.md](docs/LIVE_EDIT.md). (Y)

- Live layout view (studio#041): the "Live" panel attached to `lohuwika live`
  shows a table per layout check with the changed values, highlighted for 2 s,
  and the errors of a board that cannot be read (E1420) while the last state
  stays. Needs LoHuWiKa with `lohuwika live` (LoHuWiKa#113). See
  [docs/LIVE.md](docs/LIVE.md#layout-checks-while-placing). (Y)

- Device and stimulus editor (studio#020): panel "Stimuli" for `[[devices]]`
  with their `stimulus`, `[[sweep]]` and `[tolerance]` of the project file
  (LoHuWiKa#335, format 1.0); all seven stimulus modes with a preview; field
  errors from `lohuwika check-project --json`, Save only without them; edits
  keep all other bytes and unknown keys; errors `STU200` to `STU207`. See
  [docs/STIMULI.md](docs/STIMULI.md). (Y)

- Live progress of a run (studio#005): Studio passes `--progress=json
  --progress-interval 0.1` to `lohuwika run` and shows a bar with percent
  (`Waiting for engine...` before the first line), the pattern state and
  period, and cache hits and misses (format of LoHuWiKa#019, schema 1). The bar
  never goes back; lines with a fraction outside 0 to 1, of a wrong type or
  over 64 KiB are dropped and logged. Other stderr lines stay log text. An
  engine without the option gives `STU040`; no second try. (Y)

- Version check with LoHuWiKa and lohuwika-emu (studio#007): `--version
  --json` of both programs at start, before each run and on "Check again",
  time limit 5 s; dialog, status-bar message and Details; Run disabled while
  the engine is incompatible or its version cannot be read; about box shows
  the real engine and emu versions; emu found through `LOHUWIKA_EMU_BIN` or
  `PATH`; errors `STU060` to `STU063`. Supported: engine API 0.1, protocol 0. (Y)

- Shared agent workflow, product plan, ticket and decision system. (Z)
- Rust workspace: empty window with menus and about dialog, state model and
  version check. (Y)
- Projects: start screen with "New project", "Open project" and recent
  projects; fixed project folders and `studio-project.toml` (format 1.0);
  errors `STU010` to `STU014`. (Y)
- Run a case with the `lohuwika` program and stop it: case list, Run, Stop,
  state line, result list; setting `lohuwika_path`; errors `STU030` to
  `STU034` (studio#004). (Y)
- Release archives `scripts/package.sh` and `scripts/package.ps1` with
  `dist/SHA256SUMS`, byte-identical per commit; README names the LoHuWiKa
  download (studio#016). (Z)
- Library browser and part editor (studio#018): panel with category tree and
  search, form per part parameter with unit, range and help, live
  `lohuwika-libcheck` findings at the fields, curve preview, save with `.bak`,
  import with keep/replace/rename; errors `STU180` to `STU188`. See
  [docs/LIBRARY.md](docs/LIBRARY.md). (Y)
- Import buttons (studio#003): "Import KiCad files", "Import library",
  "Import simulation case" copy files into `kicad/`, `libraries/`, `cases/`;
  source never changed, name clash gives ` (2)`, result list per file, files
  in the project tree; own minimal KiCad reader (no KiCad code); errors
  `STU020` to `STU024`. (Y)
- Netlist editor (studio#015): line numbers, SPICE colours, undo/redo,
  find, save (`*` while unsaved), Run saves first, "New case" template;
  LoHuWiKa messages with `<netlist>:<n>:` or `line <n>` mark the line, click
  jumps there; "Check" only if LoHuWiKa offers `lohuwika check`; errors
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
  errors `STU120`, `STU121`. Needs LoHuWiKa with `--report` (LoHuWiKa#055). See
  [docs/CHECKS.md](docs/CHECKS.md). (Y)
- Test runner (studio#019): "Tests" panel lists `[[tests]]` of the project
  file `<name>.lohuwika.toml` (old `.mspice.toml` found); Run all, Run
  selected, Stop tests; table name, status, duration, failing check, value;
  one `lohuwika test --test <name> --json -o <csv>` per test (LoHuWiKa#141,
  spec `docs/api/test.md` in LoHuWiKa); JSON read first, so a test in
  `error` (exit 1) shows the engine message; crash of one test = row `error`
  with exit code and stderr error line, the others run; click on a failing
  row opens the waveform at the failing time with the probed signals; no
  `--threads` yet (engine has none); errors `STU190` to `STU192`. See
  [docs/TEST_RUNNER.md](docs/TEST_RUNNER.md). (Y)
- Report view (studio#021): "Report" panel with all checks of `lohuwika
  report --list-checks`, grouped by source, select all/none, search;
  selection saved as `[report] exclude` in `<name>.lohuwika.toml`; Studio
  keeps `[report] sources` on the newest run report of every case; "Export
  PDF" (`--pdf results/report.pdf`) with the `report: wrote ...` line, "Open"
  with the system viewer; "Auto-regenerate" (`--watch`) shows the last
  regeneration line and ends the process at once when turned off; no results:
  `Run the project first`; errors `STU210` to `STU212`. Needs LoHuWiKa with
  `lohuwika report` (LoHuWiKa#096). See [docs/REPORT.md](docs/REPORT.md). (Y)
- Live Monte Carlo view (studio#022): panel "Live" starts `lohuwika run --mc
  <n> --live stdout` of the selected case or attaches to a stream on
  `127.0.0.1:<port>`; per measurement a histogram of 20 bins and min, max,
  mean, σ, the yield as number and bar, the 10 worst runs; a click on a run
  runs it again with its seed (`-o <dir>/`) and opens its waveform; at most
  10 updates per second; lines of an older `board_rev` ignored; errors
  `STU220` to `STU222`. Needs LoHuWiKa with `--live` (LoHuWiKa#112). Layout
  lines: studio#041. See [docs/LIVE.md](docs/LIVE.md). (Y)
- Pictures for README and website (studio#013): `docs/img/waveform.png`,
  `editor.png`, `about.png`, `social-preview.png` from
  `scripts/screenshots.sh` (buck example of LoHuWiKa#059); software renderer
  `SoftwareRenderer` draws the GUI on the CPU, same bytes per run. (Z)
- CPU core slider per project (studio#006): slider "CPU cores" in the run
  panel with Auto and 1 to the logical cores of this machine; saved as
  `threads` in `studio-project.toml` (`"auto"` or a whole number from 1,
  missing means Auto, format stays 1.0); every run passes
  `lohuwika run --threads <n|auto>` (LoHuWiKa#008); a saved value above the
  cores here is used clamped and the file is kept; errors `STU050` (engine
  without `--threads`) and `STU051` (invalid value). (Y)
- CI job `engine` (studio#032): builds LoHuWiKa `dev` and runs every
  `#[ignore]` test of `studio-core` except the lohuwika-emu one; the Linux
  test job fails on `skipped: file writable (root?)`
  (`scripts/check-skips.sh`). See [docs/TESTING.md](docs/TESTING.md). (none)
- Local full run `scripts/full-test.sh` (studio#040): all tests except
  `speed_slow` in parallel, then `speed_slow` alone, as in CI;
  `scripts/check-skips.sh --list` fails on a test without a result line
  (`missing test in full run: <test>`). See [docs/TESTING.md](docs/TESTING.md). (none)
- Tests for pane modes and `NO_SIGNAL` of the waveform panel, the
  `OPEN_AT_FAILURE` hover, the colours of `-`, `error`, `queued` and
  `stopped` rows, the undo limit `UNDO_MAX` and `line_of` (studio#039). (none)
- Tests for stimulus editor paths without a test (studio#054, cleanup 047
  F26): `STU206` for `sweep` in another form, `STU201` (file not UTF-8),
  `STU204` for an IO error at save, `STU030` from `CliProjectChecker`,
  "Reload" after `STU205`, `project_libraries` with `libraries/`, the steps
  preview default from the part's `[[drives]]`, and "Add stimulus"
  pre-filled with the first free drive. (none)

### Fixed

- Live edit: "Start live" reads a changed netlist again; a slider that was not moved takes the new value. Before, the run
  used the new value and the slider showed the old one (studio#063). (Z)
- A run without firmware no longer shows the lohuwika-emu state of an older run after "Check again" (studio#064). (Z)
- Dependencies `zbus` 5.19.2 and `zvariant` 5.15.2 (accessibility on Linux, through `eframe`): fixes of RUSTSEC-2026-0724,
  RUSTSEC-2026-0740 and RUSTSEC-2026-0741. The CI job "Dependencies and licences" is green again. (Z)
- Stimulus editor: the "drive" field of "Add stimulus" no longer shows the
  text of another device after a device removal, "Reload" or another
  project; a pre-filled drive is always one of the device's own part
  (studio#061). (Z)

- Full run: `scripts/check-skips.sh --list` no longer reports a passed test
  as `missing test in full run` when another test's output is on the same
  line as its result (studio#059). A test without a result is still
  reported. (none)

- GUI test `progress_rate` no longer fails on a busy Windows runner: it
  measures the CPU time of the GUI thread per frame (50 ms unchanged); the
  wall-time check is kept as `speed_slow::progress_rate_wall_time`, run
  alone (studio#058, TC-058-1). (none)

- Stimulus editor: a half-filled stimulus form (studio#049) no longer shows
  up at another device with the same drive and text. It is dropped on
  "Reload", when another project opens and with its device; it moves with its
  device when an earlier device is removed (studio#057). (Z)

- Stimulus editor, list sweep (studio#056): a value with a line break, a tab
  or another control character is shown with TOML escapes (`"a\nb"`), so an
  edit of the "values" line keeps it as it was. Before, such a value with a
  `\` or `"` changed on any edit of the line. (Z)

- Stimulus preview (studio#052): the time range under the plot starts at the
  first drawn time, as the plot does (`steps 1:5 2:6` without a default:
  `5 .. 6 | 1 .. 2.5 s`, before `0 .. 2.5 s`). Previews from 0 s keep their
  text. (Z)

- Stimulus editor: "Add stimulus" no longer replaces the stimulus of a drive
  that has one. The button is disabled with a note naming the drive
  (studio#053). (Z)

- Stimulus editor (studio#051): a check that ends without an answer (the
  checker failed inside Studio) now shows `STU202` `check stopped
  unexpectedly` at once; before, Save said "checking" until the next edit.
  The `.studio-check-*` copy is removed in this case too. (Z)

- Stimulus editor: clearing a middle field of a stimulus (ramp "to", random
  "mean") no longer moves the later values into the wrong fields. The text is
  written again when the field is filled; a note names the field. A text
  field keeps what was typed while it has focus, so a space typed at the end
  of the sweep "values" line no longer disappears (studio#049). (Z)

- Stimulus editor, list sweep (studio#050): a value with a space, a quote or
  no text is shown in quotes (`"1 k"`), so an edit of the line keeps it one
  value. Before, `values = ["1 k", "2 k"]` became `[1, "k", 2, "k"]` on the
  first edit. Values without spaces are shown and split as before. (Z)

- Stimulus editor: a tolerance change no longer deletes `[tolerance]` items
  written as `[[tolerance.items]]`, an inline table or a list with an entry
  that is no inline table. Such a change is refused with `STU206` at
  `tolerance.items`, and the file stays byte for byte (studio#048). (Z)

- Tests panel: `lohuwika test` gets the part libraries as `--library`, the
  same lookup as the stimulus editor, so projects with `[[devices]]` run
  instead of failing with E1516 (studio#046). (Z)

- Live panel: the hover text of a disabled "Start Monte Carlo" names the real
  reason (studio#044). No case: `Select a case first`. A running stream: `A
  Monte Carlo stream is running. Stop it first`. A blocked engine: the engine
  message of the version check (studio#007). (Z)
- Report tests expect the PDF path with the separators of the OS; Windows CI
  was red (studio#035, TC-035-1). (none)
- Run tests no longer fail now and then on a busy machine: `run_after_finish`,
  `fake_runs_ok` and `new_engine_no_error` do not expect `Running` from the
  first `poll` of a short fake run; `Running` of a live process has its own
  test (studio#043, TC-043-1 to TC-043-3). (none)
- Live panel GUI test expects the case path with the separators of the OS,
  and its fake engine survives a failed check: a failure no longer aborts
  the test binary. Windows CI crashed with `0xc0000409` (studio#045,
  TC-045-1). (none)
- Windows: a message about an included file with a drive letter
  (`C:\p\lib\models.inc:4: error: ... (line 4)`) no longer marks line 4 of
  the case in the netlist editor (studio#036). A location of the case itself
  with a drive letter still marks its line. (Z)
- Check results: a click on a measurement whose time is outside the zoomed
  waveform view now moves the view to the time, with the same span; a time
  inside the view keeps the range (studio#038). (Z)
- Check results, report 1.0: `find ... at  =  3m` with more than one space
  or a tab around `=` now gives its time, like `at=3m` (studio#037). (Z)
- Engine test `needs_engine_report_1_1` accepts every report 1.x from 1.1 on;
  LoHuWiKa `dev` writes 1.4 (studio#033, TC-033-1). (none)
- Check results: click on a measurement moves cursor 1 to its `time` of
  report 1.1 (LoHuWiKa#142), also `trig/targ`, `max`, `min`; `time` `null`
  (e.g. `avg`) keeps the cursor, hover text says why. Report 1.0 as before
  (`find at=` from the netlist) (studio#031). (Z)
- Library panel: `lohuwika-libcheck` and the start folder `library/` are found
  next to the `lohuwika_path` of File > Settings first, then `LOHUWIKA_BIN`, then
  `PATH`; after Save in the settings the next opened part uses the new path
  (studio#025). (Z)
- Run panel: opening or creating another project stops a running run and
  clears the selected case; "Run" waits for a case of the new project. A
  failed open (`STU012`, `STU013`) shows its error in the project view; the
  open project, its case and run stay (studio#026). (Z)
- Waveform panel: cursor fields and value table in their own column right of
  the plot (table was cut off at 1000 px window height); last time axis label
  shifted inside the view; `1/Δt` with 4 significant digits and SI prefix
  (`666.7 Hz`, `1.500 kHz`); the result of a running run is listed only when
  the run has ended (studio#028). (Z)
- Part editor: a Save click was lost when a check result arrived just before
  it (status line moved the button). Save and Close now sit at the top of the
  editor; library GUI tests wait for the save result (studio#027). (Z)
- Tests: read-only save and write tests no longer fail as root (Docker, CI);
  they probe first and print `skipped: file writable (root?)` (studio#023). (Z)
- Tests: waveform redraw test (008 C4) measures CPU time of the drawing
  thread, limit 16 ms unchanged; no longer fails on a busy machine. Wall-time
  check kept as `speed_slow` test (studio#029, TC-029-1). (Z)
- `Cargo.lock`: serde 1.0.229 (yanked) updated to 1.0.230; `cargo deny`
  passes again (studio#017). (Z)

