# 035 - Progress

Updated: 2026-12-26 UTC

## State

Test bug fixed (TC-035-1). Branch pushed; waiting for CI `Test (windows-2025)`.

## Next step

Green Windows job, then merge (full run, SUMMARY.md, archive).

## Decisions and assumptions

- 2026-12-26: the test is wrong, not the product. Studio passes
  `dir.join("results").join(REPORT_PDF)` (`ReportSession::pdf`) to `--pdf`;
  LoHuWiKa and `fake-engine` echo that text in `report: wrote <file>`. So the
  user sees native separators (`C:\...\results\report.pdf`). The test built
  `join("results/report.pdf")`, which keeps `/` on Windows.
- 2026-12-26: line 640 (`needs_engine_report`, ignored, real engine) had the
  same mixed path; fixed with the same helper `pdf_path`.

## Rejected approaches

- Normalise the path in the product: Studio already shows native separators;
  the engine prints the path it got.
- Local Windows reproduction with Wine: Wine and the `x86_64-pc-windows-gnu`
  target exist, but no MinGW linker, so no Windows test binary can be linked.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p studio-core --test report` | `ok. 24 passed; 0 failed; 1 ignored` |
| C2: expected file name `reportX.pdf` (local only) | `FAILED. 22 passed; 2 failed` (`export_writes_pdf_and_status_shows_path`, `watch_shows_new_regeneration_line`) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check`, `cargo deny check` | ok |

## Test changes

- TC-035-1: expected PDF path with OS separators (helper `pdf_path`). Comment
  at the helper, `docs/TEST_CHANGES.md`, board, commit.

## Open problems

- Windows verdict only from CI.
