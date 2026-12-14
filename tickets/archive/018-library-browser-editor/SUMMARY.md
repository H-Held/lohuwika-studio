# 018 - Summary

- Result: done. Library panel (menu bar **Library**: tree by category,
  search by id, `compatible`, description; id, category, pins, licence per
  part), part editor (one field per `[[parameters]]` entry with unit, range,
  help), live `lohuwika-libcheck` findings at the fields (300 ms debounce,
  background thread, temp copy), curve preview, save with `.bak`, import with
  keep/replace/rename. Errors `STU180` to `STU188`. Docs `docs/LIBRARY.md`.
- Merged into: `dev`
- Version impact: Y
- Last complete progress: commit `1e1deb7`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | libcheck call `lohuwika-libcheck check --format=json <file>` instead of `--json` | real CLI of LoHuWiKa has no `--json` |
| 2026-12-11 | Form fields = `[[parameters]]` entries; edited value = `default`; unit, `min`/`max`, `description` shown; part header read-only | eval C3/C4/C12 name parameter fields |
| 2026-12-11 | Table fields = `[[curves]]` with CSV file; preview only, no curve editing | no `l_vs_current` in the library; curves are the only tables |
| 2026-12-11 | Finding at a field if its line lies between the field's `[[parameters]]` header and the next table header; others under "Other findings" with line | libcheck reports file/line, no field path |
| 2026-12-11 | Save with `toml_edit`: only values change, layout, comments, field order stay | "same formatting as the library" |
| 2026-12-11 | Write access checked before `.bak` is made | read-only file: no `.bak`, edits stay (C8) |
| 2026-12-11 | libcheck lookup: `lohuwika_path` (program or folder), `LOHUWIKA_BIN` (program or folder), `PATH` | same order as 004's engine lookup |
| 2026-12-11 | Default library: `library/` next to the programs or two levels up (`target/release`) | release archive and source checkout layouts |
| 2026-12-11 | Import: new parts to the same relative path (`_2` on clash), missing curve files copied, never overwritten; replace keeps `.bak`; rename writes `<id>.toml`; ids checked before any write | no data loss, no partial import |
| 2026-12-11 | Extra codes `STU183` libcheck failed, `STU184` cannot read part, `STU185` invalid id, `STU186` id taken, `STU187` cannot import, `STU188` cannot read curve | reserved range STU180-189 |
| 2026-12-11 | Status bar = bottom panel shown with the library panel | no app status bar on `dev` yet |
| 2026-12-11 | New deps `serde_json` 1.0.157 (+ `zmij`, `itoa`), `toml_edit` 0.25.21 direct (already in lock) | JSON report, format-keeping edits; MIT / Apache-2.0 |
| 2026-12-11 | Test-only bin `fake-libcheck` in studio-core | same pattern as 004's `fake-engine`; cross-platform CI |

## Rejected approaches

- Serialising the whole part with `toml`: loses comments and layout.
- Checking a temp file next to the original: pollutes the library, fails in
  read-only folders.
- `egui_plot`: extra dependency for one line plot; painter is enough.

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked` (Linux) | all passed; new: core `library` 34 (+1 ignored), app `library` 12 |
| C1-C12 | covered by `crates/studio-core/tests/library.rs` and `crates/studio-app/tests/library.rs` |
| ignored test against real `lohuwika-libcheck` + LoHuWiKa `library/` (see docs/TESTING.md) | passed locally |
| `cargo fmt --check`, clippy Rust 1.100 (Docker) `-D warnings` | exit 0 |
| `cargo deny --locked check` | `advisories ok, bans ok, licenses ok, sources ok` |

## Test changes

None.

## Not verified, open points

- Panel screenshot in `evidence/` (manual): task for Henry.
- Windows and macOS only through CI.
- After studio#004 is on `dev`: call `LibraryPanel::set_lohuwika_path(settings.lohuwika_path)`
  at start and after Settings save; until then libcheck is found by
  `LOHUWIKA_BIN` and `PATH`, and the `STU181` text names File > Settings.
- LoHuWiKa release archive has no `lohuwika-libcheck` (noted in docs/LIBRARY.md).
