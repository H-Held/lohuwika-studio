# Check results

Studio#014. PASS/FAIL of `.meas`/`.check` (LoHuWiKa#054) next to the curves,
the same result CI sees.

## Run

- Run starts `lohuwika run -o <result>.csv --report json <result>.json <case>`
  (LoHuWiKa#055, `docs/api/report.md` in LoHuWiKa). Needs an LoHuWiKa with
  `--report` (LoHuWiKa `dev` since 2026-12-09); an older one fails with a
  usage error.
- Exit 0: `Finished`. Exit 3 (a `.check` failed): also `Finished`, with
  failed checks. Exit 1 and other codes: `Failed` as before (studio#004);
  result and report are removed.

## Checks pane

- Right side, next to the waveform panel; shown when the report has
  measurements or errors, or cannot be read.
- Table `name | value | unit | min | max | result`, one row per `.meas` in
  netlist order. Value with 6 significant digits (`undefined` when not
  reached); `-` = no limit. Result `PASS` green, `FAIL` in the error colour,
  `-` = no `.check`. Report errors below (e.g. `error E1001: 1 of 1 checks
  failed`).
- Status bar (bottom): `<passed>/<total> checks passed`; total = rows with a
  `.check`.
- Results list or "Open result": `<stem>.json` next to the CSV is read if it
  exists; else no pane.

## Click on a measurement

Moves cursor 1 of the waveform to the measurement's time. Names with a time
are links.

- Time known only for `.meas tran <name> find <signal> at=<t>`: `<t>` from
  the netlist line (SPICE suffixes `3m`, `2u`, `10ms`; `{param}` gives none).
- Report 1.0 has no time field. `trig`/`targ`, `max`, `min` and the others
  have no time in Studio: click does nothing (hover text says so).
  Computing them would copy LoHuWiKa measurement logic.

## Errors

| Code | Text |
|---|---|
| STU120 | `check report <file> cannot be read: <reason>` (missing file, invalid JSON, `field '<f>' missing or wrong type`, `unknown result '<r>'`). Curves still shown |
| STU121 | `check report version <v> not supported` (MAJOR not 1). Curves still shown |
