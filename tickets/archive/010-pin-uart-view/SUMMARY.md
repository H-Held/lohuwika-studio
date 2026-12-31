# 010 - Summary

## Result

After a run with firmware the waveform panel shows one digital row per pin under the curves (edges, PWM with dead time and second pin, pulses), the
level of each pin at the cursors and a UART console with text or hex. A click on a line sets cursor 1. Errors `STU090` to `STU092`.
Docs: `docs/WAVEFORMS.md`, "Pins and UART". Version impact: Y.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | a `pwm` is kept as one pattern, edges are computed for the visible range only | a run can have 1e10 edges |
| 2026-12-31 | more than two changes per pixel are drawn as a filled block | same idea as min/max of the curves |
| 2026-12-31 | a pin is low before its first event | LoHuWiKa: `out` starts at `v_low`, `in` sends its first level only when it is high |
| 2026-12-31 | no row for pins without a level event; the bits of a UART frame are not drawn | the events file has no baud rate |
| 2026-12-31 | a run counts as a firmware run when `<result>.cosim.toml` exists | also right for a result opened from the list |
| 2026-12-31 | a line ends at the line feed or after 256 bytes, each pin on its own | binary data has no lines; two pins must not mix |
| 2026-12-31 | `STU092` for an events file that exists but cannot be read | `STU090` says "missing" |
| 2026-12-31 | the endpoint name is in the label only when the file has several | shorter names |

## Tests

| Command | Result |
|---|---|
| `scripts/full-test.sh -j 5` at `47e08aac` (Linux, local) | 702 passed, 0 failed, 16 ignored |
| 17 planted faults in reader, drawing and console | all found; two of them only after two more tests |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check`, `cargo deny check` | ok |
| CI at `47e08aac` | Linux, Windows, macOS, real engine, licences: success |

C1 to C15: `crates/studio-core/tests/events.rs` (17 tests) and `crates/studio-app/tests/gui/pins.rs` (10 tests). The panel was also checked by picture
(software renderer) with edges, a half-bridge, a fast PWM and UART lines.

## Test changes

None.

## Open points

- Not tried by hand in a real window or on Windows. A run of the real programs in the panel is part of studio#011.
- Not drawn: the dead time that LoHuWiKa adds when a running pair changes to 0 % or 100 %.
- Last complete progress: commit `47e08aac`.
