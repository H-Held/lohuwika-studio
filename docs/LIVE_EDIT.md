# Live edit

Studio#012. Turn a value with a slider while the circuit runs and see the
curve react.

**Interface: LoHuWiKa spec.** Methods, messages and errors of the session are
defined by LoHuWiKa:
[docs/api/session.md](https://github.com/H-Held/lohuwika/blob/dev/docs/api/session.md)
(LoHuWiKa#074). This file only says what Studio does with it. Engine-facing
code: `crates/studio-core/src/live_edit.rs` only.

## Panel

- Menu bar button "Live edit" opens the panel (right). "Start live" runs the
  selected case with `lohuwika session` from time 0. The curve grows in the
  waveform viewer as `<case> (live)`. Another result stays when you open one;
  "Show curve" brings the live curve back.
- "Add slider" lists R, C, L and constant sources with a plain number in the
  netlist. Not in the list: expressions, sources with a waveform, values in
  subcircuits, library parts and included files.
- A slider goes from a tenth to ten times the value, logarithmic; sources
  from 0 to twice the value. `min`, `max` and `log` can be changed.
- A value is sent once, when the slider is released or a number is typed. It
  counts from the time the run has reached.
- "Pause" and "Resume"; the pause is not caught up. "Stop live" ends the
  process at once; curve and sliders stay. The next start uses the values of
  the sliders. The netlist file never changes.
- You changed the netlist: "Start live" reads it again. A slider you did not
  move takes the new value, a moved one keeps its own. A slider without its
  element goes.
- "Speed": simulated time per real second, 1 ms, 10 ms (default), 100 ms or
  1 s. An engine that is slower runs behind.
- "Step (ms)": longest simulated time of one request, 10 ms at the start, at
  least 1 ms. At a low speed the requests are shorter, so that the curve
  moves about 10 times per second.
- Another case, another project or closing Studio ends the run.

## Messages

| Case | Text |
|---|---|
| STU110 | `live session error: <E-code and text>`: the session refused something. The run pauses, all values stay, the slider goes back |
| STU111 | `live session ended (exit <code>)`: the process ended by itself, for example a LoHuWiKa without `session`. Below it: its last line on standard error |

## Limits

- Studio keeps at most 1 000 000 values (samples times signals). The oldest go
  first. The engine keeps all samples until the run ends: start a run of hours
  again from time to time.
- No firmware co-simulation. A case that is not saved runs as the file is.
