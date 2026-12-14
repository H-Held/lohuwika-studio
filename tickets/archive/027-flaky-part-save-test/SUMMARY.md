# 027 - Summary

- Result: done. Cause found and reproduced: product bug (R2), not
  `harness.run()` timing. Fixed in `crates/studio-app/src/library.rs`.
- Version impact: Z (fix; CHANGELOG "Fixed")
- Fix commit: `a9b3356`. No `PROGRESS.md` was written (short ticket).

## Cause (R1)

- Save click lost by a layout shift. `open_part` starts a check at once;
  the "lohuwika-libcheck: ..." line appears when its result arrives. It sat
  above Save. If the result came after the frame that gave the Save rect
  and before the click frames (slow check thread, CI load), the hover frame
  took the result, drew the new line and moved Save one line down. Press
  and release then hit the old position: no click.
- Evidence: CI trees of both failures (macOS-15 run 49272772171,
  ubuntu-24.04 run 49276444493) show "lohuwika-libcheck: no findings",
  "Checking...", "Save", "Close without saving", no error line. 024 tree
  for `part_editor_saves_with_backup`: "Close without saving" too. A handled
  Save on a writable file sets "Close" in the same frame, so Save was never
  handled.
- Reproduced: new test `part_editor_save_click_while_check_finishes` with a
  gated checker (result released between rect and click): failed 20/20
  before the fix, `is_modified()` still true.
- R1 (run stops early) ruled out: egui 0.37 asks an immediate repaint for
  every frame with input, so `run()` always steps one frame after the
  release frame. Control test (check busy during click, one `run()`,
  "Saved" shown): 50/50 passed before the fix. Not committed.

## Fix (R2)

- Save and Close (with "Saved" / save error under them) moved to the top
  of the part editor, under the file path. Check state, findings and curves
  below can no longer move them. Docs: `docs/LIBRARY.md`.
- Tests: helper `wait_until` (steps frames, 10 ms sleep, limit); `wait_for`
  uses it. `part_editor_saves_with_backup` waits for "Saved",
  `part_editor_save_errors_on_read_only_file` for the `STU182` prefix,
  10 s limit each. Other `library.rs` tests: background results already
  used `wait_for`; import/load/curve results are made in the GUI thread.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Buttons to the top, not a fixed-height status line | findings under fields move a bottom Save too; top row never moves |
| 2026-12-14 | Waits added although the save result is synchronous | same pattern as 015; a lost click still fails after 10 s (C3) |

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: cause and evidence above |
| C2 | pass: `part_editor_saves_with_backup`; file has `default = "4.7 kOhm"`, `.bak` = original (asserts unchanged) |
| C3 | pass: fix reverted: new test 10/10 failed; Save made a no-op: all 3 save tests fail (10 s wait limit) |
| C4 | pass: 0/200 failed, 0/50 failed with 12 extra busy loops (twice: 0/200 + 0/50 also before the last test edit) |
| C5 | pass: `part_editor_save_errors_on_read_only_file`, `STU182` text unchanged |

## Tests

| Command | Result |
|---|---|
| `cargo test --release --locked -p lohuwika-studio --test library` x200 (load average 25-31 from other builds) | 0 failed |
| same x50 with 12 busy loops (load average about 40) | 0 failed |
| `cargo test --workspace --release --locked --no-fail-fast` | 213 passed, 1 failed, 2 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Docker `rust:1.100`, cargo 1.100.1) | clean |
| `cargo fmt --check` (local and 1.100.1) | clean |
| `cargo deny check` | not run: not installed here; no dependency change |

The one failure: `waveform::speed_medium::waveform_redraw_20_signals_1e6_points`
(studio#008, 16 ms limit), median 20.7-29.9 ms in 5 runs at load average 25-41
from parallel agents. Code not touched here; 008 SUMMARY lists it as load
risk. Rerun on an idle machine before the merge.

## Test changes

None. No expectation or limit changed; waits and one new test added.

## Open points

- Waveform bench rerun on an idle machine (see above).
- Not merged, not pushed: caller does it.
