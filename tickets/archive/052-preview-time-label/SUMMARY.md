# 052 - Summary

- Result: done. The text under the stimulus preview names the drawn time
  range: `<low> .. <high> | <t0> .. <t1> s`. `steps 1:5 2:6` without a drive
  default shows `5 .. 6 | 1 .. 2.5 s` (before `0 .. 2.5 s`). Previews that
  start at 0 s keep their text.
- Code: `Preview::range_text` (`crates/studio-core/src/stimuli/mode.rs`),
  shown by `plot` (`crates/studio-app/src/stimuli_panel.rs`). Docs:
  `docs/STIMULI.md` ("Preview").
- Merged into: dev.
- Version impact: patch (Z), CHANGELOG under "Fixed".
- Last complete progress: commit `49e3d22`, `tickets/052-preview-time-label/PROGRESS.md`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | Label text built in `studio-core` (`Preview::range_text`), not in the widget | testable without a window (AGENTS.md) |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test stimuli`, panel fix reverted (local only) | `steps_preview_label_starts_at_first_time ... FAILED`; 10 passed, 1 failed |
| same with the fix | `test result: ok. 11 passed; 0 failed` |
| `cargo test --release --locked -p studio-core --test stimuli` | `test result: ok. 41 passed; 0 failed; 2 ignored` |
| `scripts/full-test.sh -j 4` (`c85ff3d`, with 053, Linux) | `full run: ok`; step 1: 580 passed, 0 failed, 13 ignored; step 2: `speed_slow::waveform_redraw_wall_time ... ok`; step 3: 594 listed tests, none missing |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| GitHub Actions `rust` on the branch (`cc8fd60`, run 51941367808) | all 5 jobs green: Linux, macOS, Windows, real engine, dependencies |

New tests: core `range_text_starts_at_the_first_time` (C1, negative: steps
from 1 s, a pwl file from 2 s) and `range_text_from_zero_unchanged` (C2,
positive: sine, ramp; no points gives no text); app
`steps_preview_label_starts_at_first_time` (C1, fails before; the old text
is not shown).

## Test changes

None. Only new tests.

## Open points

- None.
