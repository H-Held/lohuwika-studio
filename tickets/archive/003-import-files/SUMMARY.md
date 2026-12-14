# 003 - Summary

- Result: done. Three buttons above the project view: "Import KiCad files",
  "Import library", "Import simulation case". One dialog, several files.
  Files are copied into `kicad/`, `libraries/`, `cases/`; result list per file;
  files shown in the project tree. S1 stays open.
- Core: `studio-core/src/import.rs` (`classify`, `import_files`,
  `FileChooser`, `ImportButton`), `studio-core/src/kicad_sexpr.rs` (own
  reader, `read_kicad`), errors `STU020` to `STU024`, `Workspace::import`,
  `Workspace::tree`, `Project::entries`.
- App: `NativeChooser` (rfd `pick_files`), `App::with_file_chooser`, import
  bar, tree entries, KiCad note with disabled "Run", "Import results" list.
- Merged into: `dev` (by the main session)
- Version impact: Y

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | Buttons in a bar always visible, disabled without project | R: disabled with tooltip "Open or create a project first"; the project view only exists with a project |
| 2026-12-11 | New `STU024` `cannot import: open or create a project first` for `Workspace::import` without project | Negative core test needs an exact error; `STU003` would need new `Action` variants and a chooser in `apply` |
| 2026-12-11 | `FileChooser` as own trait, `App::with_file_chooser`; `App::new` unchanged with native chooser | R8; keeps all existing tests and the `App::new` API |
| 2026-12-11 | `library.toml` chosen, or a folder with one: the whole folder is copied to `libraries/<folder>` (clash: `<folder> (2)`) | R1 "a folder that contains one"; a library is its folder with curves and parts. 018's part import (keep/replace/rename into a library) stays separate: different job |
| 2026-12-11 | Library folder: total limit 256 MiB (`STU022` with the folder path); folder containing the project rejected (`STU021` `folder contains the project`); depth limit 32 | Copying into itself never ends; links followed (R7), so a depth limit stops link loops |
| 2026-12-11 | Content checks: KiCad by own reader; `*.lohuwika.toml` must be non-empty TOML; SPICE files only non-empty | Ticket: no SPICE parsing (LoHuWiKa does it); SPICE files may be Latin-1, so no UTF-8 check |
| 2026-12-11 | Extra reasons: `unterminated string at line <n>`, `.kicad_pro` `invalid JSON: ...` / `expected a JSON object`; unbalanced: line of the innermost open list, or of the extra `)` | Needed for complete checks; same `STU021` form |
| 2026-12-11 | Reader treats `\` escapes in strings and a UTF-8 BOM; title only from `(title_block (title ...))` of the top list | Minimal per R3; sheets not read |
| 2026-12-11 | `*.lohuwika.toml` keeps `.lohuwika.toml` as extension on clash (`amp (2).lohuwika.toml`) | Name must still end in `.lohuwika.toml` to be a case |
| 2026-12-11 | Results accumulate per open project (max 100), cleared on project change | C16 wants three imports in one view |
| 2026-12-11 | Writes use `create_new`; on write error only our new file/folder is removed | Never overwrite (R2), no half files |
| 2026-12-11 | Licence test: package flagged when every `OR` choice contains GPL (also `AND GPL`, old `/` form) | Current tree has `r-efi` and `self_cell` dual-licensed with GPL options; deny.toml allows them via the other licence. `cargo deny` stays the full check |
| 2026-12-11 | Chosen `library.toml` missing: `STU023`, nothing copied | Else the parent folder would be copied without a library file |
| 2026-12-11 | Missing source file: `STU023` exact text on Unix, OS text on Windows | OS message differs per system |
| 2026-12-11 | Tree read from disk only after project change and import, not every frame | Cost per frame |

## Rejected approaches

- A KiCad parser crate: licence risk and more than R3 needs.
- Snapshot test for C16 in the repo: needs `egui_kittest` feature `wgpu` and
  `image` as new dev dependencies and a GPU in CI. Done as local experiment.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` | 131 passed, 0 failed, 1 ignored (Linux, normal user) |
| C1-C4, C13, C14: `cargo test -p studio-core --release --locked --test import` | 21 passed |
| C5, C6: `... --test kicad_sexpr` | 6 passed |
| C8: `... --test licence` | 3 passed (real tree clean, injected GPL/LGPL/AGPL found) |
| C9-C12, C15, C17: `cargo test -p lohuwika-studio --release --locked --test gui` | 15 passed |
| C7: `cargo deny --locked check` | advisories ok, bans ok, licenses ok, sources ok |
| C16 (manual): local kittest render with wgpu (not committed), hand-made `.kicad_sch`, `library.toml` folder, `.cir` | 3 lines `imported`, tree `libraries/mylib`, `kicad/fan.kicad_sch` with note and disabled Run, `cases/amp.cir`; 1.6 s |

## Test changes

None of existing tests. New test `target_not_writable_gives_stu014_and_source_untouched`
skips as root, same pattern as studio#023 (prints `skipped: file writable (root?)`).

## Open points

- S1 stays open (task part).
- C16 screenshot was rendered offscreen by kittest, not taken from the native
  window with the native dialog; a check by hand in the real window is still
  useful.
