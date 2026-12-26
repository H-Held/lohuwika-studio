# 006 - Summary

## Result

- `threads` in `studio-project.toml` (`"auto"` or a whole number from 1;
  missing = Auto; format stays 1.0), saved with `toml_edit` when the slider
  moves (R1). `crates/studio-core/src/threads.rs`: `Threads`, `CoreCount`,
  `SystemCores`, `CoreChoice` (positions, clamping, label, R4 text).
- `CliRunner` always passes `--threads <n|auto>` (R2); `STU050` for exit 2
  with `unknown option '--threads'` (R6); `STU051` for invalid values (open
  with Auto, file unchanged). Studio does no thread work (R5).
- Slider "CPU cores" in the run panel: Auto, 1 to the cores here; label
  `Auto (8 cores available)`; note `A change applies to the next run.` while
  running (R3); R4 text when the saved value is above the cores; `STU014`
  once when the file is read-only, value used for this session.
- Docs: CHANGELOG, `crates/README.md`, `docs/TESTING.md`, new `docs/img`.
  Last complete progress: `PROGRESS.md` at `3fb42ac`.

## Decisions

- 2026-12-26: value to the runner by `Runner::set_threads` (default no-op),
  set by the App just before each start. Reason: a new `RunRequest` field
  changes many existing test literals; the result is the same.
- 2026-12-26: Auto removes the key (rd allows "no key or auto").
- 2026-12-26: `STU050` only for exit 2 plus a stderr line with
  `unknown option` and `--threads`. Reason: other exit-2 errors stay `STU031`.
- 2026-12-26: cores unknown: slider Auto and 1, label `Auto (number of cores
  unknown)`; a saved value above 1 shows the R4 text with "1 core". Small
  text deviation: singular "core" for 1.
- 2026-12-26: `STU014` "shown once" = one label per project and one stderr
  line; later save errors add nothing.
- 2026-12-26: `project_threads` (studio#019) now uses `Threads::from_value`;
  same results. `lohuwika test` still gets no `--threads` (studio#019 scope).
- 2026-12-26: screenshots use a fixed core count of 8, so `docs/img` does not
  depend on the machine.
- 2026-12-26: read-only tests skip as root with `skipped: file writable
  (root?)`, as the existing studio#023 tests do.

## Rejected approaches

- `threads` field in `RunRequest`: needs edits in existing tests.

## Tests

- `cargo test --workspace --release --locked --no-fail-fast` after merging
  `origin/dev` e219226: 452 passed, 1 failed, 8 ignored. Failed:
  `speed_slow::waveform_redraw_wall_time` (median 21.2 ms at load 15 on 8
  cores; it draws only `WaveformPanel`, not changed here). Alone
  (`docs/TESTING.md`): failed at load 9 to 16, then passed 7 of 7 in a row at
  load 4.6 to 8.7.
- `--test threads` (`studio-core`): 11 passed, 1 ignored. `--test gui
  threads::`: 7 passed. Eval C1 to C11, C13 to C15 both kinds.
- `LOHUWIKA_BIN=<LoHuWiKa dev 72edbaf2> cargo test --release --locked -p
  studio-core --test threads --test run -- --ignored`: 2 passed (C11).
- After new pictures: `--test images` 7 passed. fmt, clippy `-D warnings`,
  `cargo deny check`: ok.
- C12 (manual restart with screenshot) not done by hand; covered by
  `core_slider` (file read back as 3) and `saved_within_cores` (slider at
  the saved value after open).
- Test changes: none.

## Open points

- `lohuwika test` has no `--threads` yet; Tests panel runs on all cores
  (studio#019 C7). When LoHuWiKa adds it, pass `project_threads` there.
- Showing threads really used needs stats output (out of scope).
- Version impact: Y.
