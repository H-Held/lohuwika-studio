# 035 - Summary

## Result

`dev` is green on Windows again. The test was wrong, not the product.
Studio passes `dir.join("results").join(REPORT_PDF)` (`ReportSession::pdf`,
`crates/studio-core/src/report.rs`) to `--pdf`; LoHuWiKa and `fake-engine`
echo that text in `report: wrote <file>`, so the user sees native separators
(`C:\...\results\report.pdf`). `crates/studio-core/tests/report.rs` built the
expected path as `join("results/report.pdf")`, which keeps the `/` on Windows.
New helper `pdf_path` builds it with `join("results").join("report.pdf")`;
the line is still compared exactly (TC-035-1).

Windows CI: run 51888401934 on 662b7da, job `Test (windows-2025)` green,
`report.rs`: `test result: ok. 24 passed; 0 failed; 1 ignored`
(https://github.com/H-Held/lohuwika-studio/actions/runs/51888401934).

## Decisions

- 2026-12-26: fix the test, not the product: Studio already shows the native
  path; normalising in the product would change nothing for the user.
- 2026-12-26: line 640 (`needs_engine_report`, ignored, real engine) had the
  same mixed path; fixed with the same helper (edge case in `rd.md`).

## Rejected approaches

- Path normalisation in `src/report.rs`: no product bug (see above).
- Local Windows run with Wine: Wine and the `x86_64-pc-windows-gnu` target
  exist, but no MinGW linker; no Windows test binary can be linked here. CI
  is the Windows evidence.

## Tests

| Check | Command | Result (summary line) |
|---|---|---|
| C1 pos | CI run 51888401934, `Test (windows-2025)` (also Linux, macOS, engine, deny) | all jobs green; Windows `report.rs` `ok. 24 passed; 0 failed; 1 ignored` |
| C2 neg | expected file name `reportX.pdf` (local only, Linux) | `FAILED. 22 passed; 2 failed` (`export_writes_pdf_and_status_shows_path`, `watch_shows_new_regeneration_line`) |
| C3 pos | `grep -c TC-035` in test comment, `docs/TEST_CHANGES.md`, board, commit 662b7da, this file | present in all five |
| C4 neg | copy of `docs/TEST_CHANGES.md` without the row, `grep -c TC-035` | 0 |
| req | `cargo test --release --locked -p studio-core --test report` | `ok. 24 passed; 0 failed; 1 ignored` |
| full | `flock ... cargo test --workspace --release --locked -j 4 -- --skip speed_slow`, then `-p lohuwika-studio --test gui -- speed_slow::waveform_redraw_wall_time --test-threads=1` (the two CI steps), merged state | see below |
| lint | `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok; `advisories ok, bans ok, licenses ok, sources ok` |

Full runs: 880a65b (dev 4d00beb merged): 36 binaries, 455 passed, 0 failed,
8 ignored; wall time alone `ok. 1 passed`. dev then moved three times (005,
038, 039, 036, cleanup 042). Final run on efb8ab6 (dev 2ef3317 merged,
`--no-fail-fast`): 39 binaries, 518 passed, 0 failed, 10 ignored, exit 0;
wall time alone `ok. 1 passed; 0 failed`. CI on the merged branch
(run 51896652306, 3e7b5e4): all jobs green.

## Test changes

- TC-035-1: `export_writes_pdf_and_status_shows_path`,
  `watch_shows_new_regeneration_line`, `needs_engine_report`: expected PDF
  path with OS separators. Row in `docs/TEST_CHANGES.md`, board, commit
  662b7da (trailer `Test-Change: TC-035-1`).

## Open points

None.

## Version impact

none (test only).

## Last complete PROGRESS.md

Commit 662b7da.
