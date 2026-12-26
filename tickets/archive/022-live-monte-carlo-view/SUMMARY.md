# 022 - Summary

## Result

Panel "Live" ([docs/LIVE.md](../../../docs/LIVE.md)): starts `lohuwika run --mc <n> --live stdout` of
the selected case or attaches to a stream on `127.0.0.1:<port>`. Per measurement a histogram of 20
bins and min, max, mean, σ; yield as number and bar; the 10 worst runs. A click on a run reruns it
(`--mc <run> --seed <seed> -o <dir>/`) and opens `<dir>/<run>.csv` in the waveform view. At most 10
view updates per second. Lines of an older `board_rev` are ignored. Errors `STU220` to `STU222`.
Logic: `crates/studio-core/src/live.rs`; panel: `crates/studio-app/src/live_panel.rs`.
R3 and the attach to `lohuwika live` moved to studio#041 (blocked on LoHuWiKa#113).

## Decisions

- 2026-12-26: R3 and the `lohuwika live` part of R1 split to studio#041. Reason: LoHuWiKa#113 is not on LoHuWiKa `dev`; its line format is not fixed (coordinator).
- 2026-12-26: Start with `--live stdout`, not `tcp:` (small deviation from R1). Reason: a short analysis can end before a TCP reader connects (LoHuWiKa#112 SUMMARY); stdout has every line. Attach covers `tcp:` streams.
- 2026-12-26: Studio shows only the numbers of the last `mc_stats`; no own statistics. Reason: AGENTS.md, never duplicate engine logic; C1 wants equal counts.
- 2026-12-26: R5 on an optional `board_rev` of any line; a newer one clears the shown state. LoHuWiKa#112 lines have none and are always read.
- 2026-12-26: Waveform of a run by rerun with the seed into `results/<stem>-mc-<UTC time>/`. Reason: eval C3 ("fake runner records seed"); keeping every run's CSV of 1000 runs costs disk.
- 2026-12-26: `Finished` when `done` equals `total` in the last `mc_stats`, any exit code (exit 3 = yield below 100 %). Otherwise `STU220` with the error line of `lohuwika`, `connection closed` or the I/O error.
- 2026-12-26: Extra code `STU222` (cannot connect) from the reserved range.
- 2026-12-26: C7 measures CPU time of the GUI thread per frame, as the waveform test of studio#029. Wall time is printed.

## Rejected approaches

- Start with `tcp:127.0.0.1:0` and read the port from `notice: live port`: lines lost for short runs.
- `-o <dir>/` on the analysis itself (every run's CSV at once): disk use for large `--mc`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test live` | 18 passed; 0 failed; 1 ignored |
| `LOHUWIKA_BIN=<LoHuWiKa dev build> cargo test --release -p studio-core --test live -- --ignored` | 1 passed; 0 failed |
| `cargo test --release --locked -p lohuwika-studio --test live` | 7 passed; 0 failed (frames: CPU max 2.2 ms, wall max 2.8 ms) |
| `cargo test --workspace --release --locked --no-fail-fast` (full, after merge of `dev`) | 506 passed, 0 failed, 10 ignored (41 binaries) |
| fmt, clippy `-D warnings`, `cargo deny check` | clean |

Eval: C1 `replay_shows_last_stats`, `start_runs_mc_with_live_stdout`, `start_shows_stats_yield_and_worst_runs`;
C2 `version_2_is_rejected`, `version_2_shows_stu221_and_nothing_else`; C3 `open_worst_run_reruns_with_seed`,
`click_worst_run_opens_waveform`, negative `open_run_needs_started_analysis`; C4 `zero_runs_show_no_runs` (both);
C5, C6 moved to 041; C7 `frames_under_50_ms_while_1000_runs_stream`; C8 `view_updates_at_most_10_per_second`,
`update_on_every_line_is_detected`; C9 `older_board_rev_ignored`; C10 `newer_board_rev_shown`;
C11 `stream_closed_early_keeps_last_state`, `engine_error_ends_stream`, `early_end_keeps_last_state`.
Stream data: `crates/studio-core/tests/data/live/mc200.jsonl`, output of the real `lohuwika` (see docs/TESTING.md).

## Test changes

None.

## Open points

- studio#041: layout lines and `lohuwika live`.
- The rerun of run k computes runs 1 to k again; LoHuWiKa has no option for one run of an analysis.
- A TCP line without a newline is read without a length limit.
- `docs/img` pictures regenerated (menu button "Live"); no picture of the Live panel yet.

## Version impact

Y (new panel).

Last complete PROGRESS.md: commit e48491b on `ticket/022-live-monte-carlo-view`.
