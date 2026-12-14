# 013 - Summary

- Result: done. `scripts/screenshots.sh` makes `docs/img/waveform.png`,
  `editor.png`, `about.png` (1600 x 1000) and `social-preview.png`
  (1280 x 640) from the real app; README shows waveform and editor with alt
  text. Use: [docs/TESTING.md](../../docs/TESTING.md#pictures-in-docsimg).
- How: `examples/screenshots.rs` (studio-app) drives the app in an
  `egui_kittest` harness (light theme, built-in fonts, pixels per point 1,
  fixed project `projects/Buck converter`, fixed result name), then
  `SoftwareRenderer` (`src/screenshot.rs`) draws the egui triangles on the
  CPU. Run = replay runner that copies the real `lohuwika run` result.
- Waveform data: buck example of LoHuWiKa#059 (`examples/buck-12v-to-5v`,
  merged on LoHuWiKa `dev`), netlist copied to
  `crates/studio-app/examples/buck-12v-to-5v.cir`, run with LoHuWiKa `dev`
  `abc8eaf` (2026-12-14) release build. Shown: `v(out)`, `i(l1)`, cursors
  1 ms and 5 ms.
- New dependencies: none. `egui_kittest` features unchanged.
- Version impact: Z
- Last complete progress: none (ticket done in one session, no `PROGRESS.md`).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Own CPU renderer, not the `wgpu` feature of `egui_kittest` | Feature unification: with `wgpu` every GUI test gets a wgpu `LazyRenderer`; the PNG export tests (008) then answer screenshots with the GPU and panic without adapter (CI runners). CPU: no GPU, no new package; plain f32 math, so the same binary should give the same bytes on other machines too (checked only here: two runs identical) |
| 2026-12-14 | Renderer follows the egui wgpu shader: premultiplied colours, blend in gamma space, bilinear texture with clamped edges, one owner per shared triangle edge | looks like the app; no double blend on quad diagonals (unit test) |
| 2026-12-14 | `SoftwareRenderer` in the `lohuwika-studio` lib, public | logic testable without window (5 unit tests); usable later for an app `--screenshot` option |
| 2026-12-14 | Generator = cargo example, not a test | exit code and message `screenshot: run the buck example first (<path> missing)` for the script (C6); examples may use dev-dependencies |
| 2026-12-14 | Replay runner instead of running `lohuwika` in the generator | real result name has the start time; fixed name keeps pictures identical |
| 2026-12-14 | Project shown with relative path `projects/Buck converter` | no local user path in a picture, same bytes on every machine |
| 2026-12-14 | README: waveform and editor at the top; `about.png` only in `docs/img` | about dialog says little; R1 asks for the file, R3 for pictures |
| 2026-12-14 | Social preview: dark background, name, one line, waveform picture scaled by area average | R4 "product name and one screenshot"; bilinear down-scaling looked noisy |
| 2026-12-14 | Size limit 500 KB = 500 000 bytes | stricter reading of R5 |

## Rejected approaches

- `egui_kittest` `wgpu` feature: see Decisions. Worked here (NVIDIA Vulkan,
  Mesa GL), but changes all GUI tests.
- Scaling the window picture with bilinear sampling for the social preview:
  aliasing in text.

## Checks of eval.md

| # | Result |
|---|---|
| C1 | pass: 3 PNG files 1600 x 1000 (`pictures_have_size_and_limit`) |
| C2 | pass: `scripts/screenshots.sh --check`: `screenshot: two runs byte-identical` |
| C3 | pass: `readme_pictures_found_with_alt_text` |
| C4 | pass: social preview 1280 x 640 (`pictures_have_size_and_limit`) |
| C5 | pass: `png_over_limit_fails` (600 000 bytes: `600000 bytes, limit 500000`) |
| C6 | pass: without result: exit 1, `screenshot: run the buck example first (target/screenshots/buck.csv missing)` |
| C7 | pass: second run with `1600x999` (example argument): all 4 files differ, `cmp` of the script fails |
| C8 | pass: `readme_broken_link_or_missing_alt_fails` |
| C9 | pass: `social_preview_wrong_height_fails` |
| C10 | pass: largest PNG 144 018 bytes (`every_png_in_docs_img_under_limit`) |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (Linux, Rust 1.97.0) | 263 passed, 1 failed, 2 ignored; failed = `speed_medium::waveform_redraw_20_signals_1e6_points` (median 22 ms, limit 16 ms) at load average 24-31 from other jobs |
| same test alone, branch and `origin/dev` `5d7c511`, back to back (load about 30) | both `1 passed`: timing flake under load, not caused by this ticket (no waveform code changed) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (Rust 1.97.0) | clean |
| same in Docker `rust:1.100` (1.100.1) | first: `chunks_exact_to_as_chunks` in `screenshot.rs`; fixed (`as_chunks::<3>()`), then clean, exit 0 |
| after the fix: `cargo test --release --locked -p lohuwika-studio` | all binaries ok (94 passed, 0 failed), incl. `gui` 41 passed |
| after the fix: `scripts/screenshots.sh --check` | byte-identical, and identical to the committed `docs/img` |
| `cargo fmt --all --check` | clean |
| `cargo deny --locked check` (0.22.2) | `advisories ok, bans ok, licenses ok, sources ok` |
| `LOHUWIKA_BIN=<LoHuWiKa dev abc8eaf>/target/release/lohuwika scripts/screenshots.sh` | `screenshot: two runs byte-identical`, `screenshot: docs/img updated` |

## Test changes

None. New: `crates/studio-app/tests/images.rs` (7 tests), 5 unit tests in
`src/screenshot.rs`.

## Open points

- R4 copies for LoHuWiKa#073 `site/img/`: not done here (LoHuWiKa repository not
  changed). LoHuWiKa `dev` already has `site/img/social-lohuwika-studio.png`
  (from LoHuWiKa#073). Owner of LoHuWiKa#073 or Henry decides whether
  `docs/img/social-preview.png` replaces it; emu and eda pictures are not
  part of this repository.
- Upload of the social preview in the GitHub settings: Henry (out of scope).
- Seen in the pictures, not changed (GUI behaviour, own ticket if wanted):
  cursor table of the waveform panel cut off at 1000 px height (left column
  not scrollable); last time axis label cut at the right edge (`6.0 m`);
  `1/Δt` and `Δt` printed with all digits (`666.6666666666666 Hz`); during a
  run the reserved empty result file is already in the result list.
- Pictures depend on LoHuWiKa output and GUI: run the script again after GUI
  changes. CI step for the script: later ticket if wanted (needs `lohuwika`).
- Archive move, board, `LOCK.md`: by the caller at merge.
