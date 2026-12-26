# 005 - Summary

- Result: Studio passes `--progress=json --progress-interval 0.1` to every `lohuwika run` and shows a live bar
  with percent, `Pattern: <status>, period <period_s> s` and `Cache: <hits> hits, <misses> misses` in the run
  panel. Before the first line: `Waiting for engine...`. Format: LoHuWiKa#019 schema 1
  (LoHuWiKa `docs/integration/PROGRESS_JSON.md`). An engine without the option gives `STU040`, no second try.
- Code: `crates/studio-core/src/progress.rs` (line reader with 64 KiB limit, parser, `Progress` state),
  `run.rs` (`Runner::take_lines`, `RunControl::progress`), `studio-app` progress panel.
- Merged into: dev
- Version impact: Y
- Last complete progress: `tickets/005-progress-display/PROGRESS.md` at commit 4735a3f.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | Field names of rd.md R1 kept; they match the real format of LoHuWiKa#019 schema 1 | Checked against PROGRESS_JSON.md and a real run; no format change needed |
| 2026-12-26 | `Runner::stderr()` and the `STU031` line leave out progress lines | The real engine writes `start` first; engine messages (studio#015) need text only |
| 2026-12-26 | A progress line with a used field of the wrong type is dropped as a problem line; an unknown `event` is skipped silently | R1 and C2; stability rule of the format: readers skip unknown events |
| 2026-12-26 | Percent rounded down; period shown with at most 6 significant digits | 100 % only at the real end; the engine gives `0.00001000218168158715` |
| 2026-12-26 | STU040 rule: exit 2 and a line with `unknown option` and `'--progress`; checked before STU050 | LoHuWiKa#019 defines no rule; text of the engine's usage error before 019 is `unknown option '--progress=json'` |
| 2026-12-26 | Progress panel shown after the first run start, hidden while idle | Nothing to show before a run |
| 2026-12-26 | `docs/img` pictures regenerated without `LOHUWIKA_BIN` | Only the progress panel changes; with the variable the engine message in the status bar would change too |

## Rejected approaches

- Reading whole stderr at the end (old way): no live values.
- `BufRead::read_line`: a huge line would be held in memory; own reader drops it while reading.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (after merging dev 4d00beb) | 475 passed; 0 failed; 9 ignored (sum of 39 result lines) |
| `cargo test --release --locked -p studio-core --test progress` (C1, C2, C4, C7, C8, C9, C12, C14 to C16) | 11 passed; 0 failed; 1 ignored |
| `cargo test --release --locked -p studio-core --test run progress_flag_passed` (C3) | in the full run, passed |
| `cargo test --release --locked -p lohuwika-studio --test gui progress` (C5, C6, C11) | 4 passed; 0 failed |
| `LOHUWIKA_BIN=<LoHuWiKa dev 72edbaf2> cargo test --release -p studio-core --test progress -- --ignored` (C10) | 1 passed |
| same with `--test run --test threads --test run_report -- --ignored` | 1, 2, 1 passed |
| C13: scratch kittest render of a real 40 ms buck run (not committed) | at 47 %: bar `47 %`, `Pattern: off, period - s`, `Cache: 0 hits, 0 misses` |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean |

## Test changes

None.

## Open points

- Studio does not pass `--steady`, so the pattern line shows `off`. Passing a probe needs its own ticket.
- Cache values stay 0 until LoHuWiKa#031 and a Studio option for `--period-cache`.
- `run::run_after_finish` (old test) failed once under load: the `ok` fake ended before the first `poll`
  (race in the test). Not changed here; candidate for the next cleanup.
- The log of text and problem lines is kept in `Progress::log()` but not shown in the GUI.
