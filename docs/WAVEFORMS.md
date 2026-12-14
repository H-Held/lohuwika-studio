# Waveform viewer

Studio#008. Oscilloscope view of a result CSV of `lohuwika run`.

## Open

- After a run: the result of the finished run opens at once (panel at the
  bottom).
- **Results** list: click a result. **Open result**: any CSV file. The
  result of a run still going is listed when the run ends (finished or
  stopped).
- **Close result** hides the panel. Closing the project closes it too.

## Format

As written by LoHuWiKa (`crates/lohuwika-cli/src/csv.rs`): header
`time,v(<node>)...,i(<name>)...`, one row per sample, numbers as C `%.10g`
(`nan`, `inf`, `-0` allowed). First column = time axis. Units from the name:
`time` s, `v(...)` V, `i(...)` A. Time must not decrease. An operating point
CSV (`name,value,unit`, `.op`) has no waveform: `STU070`.

## Use

- Signal list (left of the plot): checkbox per column. On at open: first 4 node voltages
  (`v(...)`); without voltages the first 4 columns.
- **Panes**: pane per unit (default), one pane, pane per signal. Value axis
  of each pane fits the visible data.
- Wheel: zoom time around the pointer. Drag (left): pan. Drag with right
  button: zoom box (time only). Double click or **Fit all**: whole result.
- Cursors (column right of the plot, scrolls when long): click (left) sets
  cursor 1, right click or Shift+click cursor 2; a click snaps to the
  nearest sample time. Or type the time in
  **Cursor 1 time (s)** / **Cursor 2 time (s)**. Table: value of each shown
  signal at each cursor = CSV value of the nearest sample, never
  interpolated; outside the data `-`. Lines `t1`, `t2`, `Δt`, `1/Δt`;
  `1/Δt` with 4 significant digits and SI prefix (`666.7 Hz`), `-` for
  Δt = 0.
- **Export PNG**: the view (panes and axes) as shown, in screen pixels.
- Many samples: min and max per pixel column from a min/max pyramid, so a
  single-sample spike keeps its full height.

## Errors

| Code | Text |
|---|---|
| `STU070` | `result <file> cannot be read: <reason>` (view empty; reasons: I/O error, `not UTF-8 text`, `header missing`, `operating point result (.op), no waveform`) |
| `STU071` | `result <file> line <n>: not a number '<text>'` (rows before stay shown) |
| `STU072` | `cannot write <path>: <reason>` (PNG export) |
| `STU073` | `result <file> line <n>: expected <N> values, found <M>` (rows before stay shown) |

Header only: text `no data in result`. Line numbers count the header as
line 1.
