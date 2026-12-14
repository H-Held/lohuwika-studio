# 008 - Progress

Updated: 2026-12-14 09:00 UTC

## State

Started. Reading code, MSpice CSV format (`mspice-cli/src/csv.rs`: header
`time,v(<node>)...,i(<name>)...`, numbers `%.10g`, `nan`/`inf` possible).

## Next step

Core: result reader, min/max decimation, view state, PNG writer. App: panel.

## Decisions and assumptions

- 2026-12-14: own painter, no `egui_plot`. Reason: full control of min/max
  decimation (R4), no new GUI dependency, view logic testable in core.
- 2026-12-14: PNG with `png` 0.18.1 (MIT OR Apache-2.0), already in
  `Cargo.lock` through `eframe`/`image`.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
