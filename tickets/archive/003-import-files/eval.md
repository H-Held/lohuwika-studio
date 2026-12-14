# 003 - Import buttons - Eval

## Setup

Rust 1.100.0. Commands from the repository root. Test inputs are small files
written by the tests themselves, in temporary folders. `egui_kittest` as in
studio#002.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p studio-core --release --locked --test import classify_accepts` | `A.KICAD_SCH`, `x.kicad_pcb`, `p.kicad_pro`, `amp.cir`, `library.toml` go to `kicad/`, `kicad/`, `kicad/`, `cases/`, `libraries/` |
| C2 | R1 | negative | `cargo test -p studio-core --release --locked --test import classify_rejects` | `a.txt` to the KiCad button: exact `STU020` text `cannot import 'a.txt': unsupported file type 'txt' for KiCad` |
| C3 | R2 | positive | `cargo test -p studio-core --release --locked --test import copy_identical` | copy byte-identical, source mtime, bytes and existence unchanged |
| C4 | R2 | negative | `cargo test -p studio-core --release --locked --test import name_clash` | second import of same name gives `a (2).kicad_sch`; first file bytes unchanged |
| C5 | R3 | positive | `cargo test -p studio-core --release --locked --test kicad_sexpr reads` | hand-written schematic gives kind, `version`, title; `.kicad_pro` object accepted |
| C6 | R3 | negative | `cargo test -p studio-core --release --locked --test kicad_sexpr rejects` | empty, wrong first token, binary, `(kicad_sch (a)` give exact `STU021` texts with reasons `file is empty`, `expected '(kicad_sch' at start`, `not text`, `unbalanced brackets at line 1`; no file copied |
| C7 | R4 | positive | `cargo deny --locked check licenses`; `grep -rin "kicad" THIRD_PARTY.md` | exit 0; THIRD_PARTY.md states no KiCad code, own reader |
| C8 | R4 | negative | `cargo test -p studio-core --release --locked --test licence no_gpl_dependency` (parses `cargo metadata`) | test fails when a crate with licence GPL, LGPL or AGPL is injected in a temporary copy of the metadata; passes on the real tree |
| C9 | R5 | positive | `cargo test -p lohuwika-studio --release --locked --test gui import_results` (kittest, fake chooser, 3 files) | list shows "imported", "renamed to a (2).kicad_sch" |
| C10 | R5 | negative | same test, one bad file among three | other two imported; bad one shows exact `STU021` text; app state not broken |
| C11 | R6 | positive | `cargo test -p lohuwika-studio --release --locked --test gui kicad_entry_note` | tree entry shows `KiCad files are stored only. Running needs a netlist case.` |
| C12 | R6 | negative | same test, click "Run" on the KiCad entry | no run started, no process, no error code |
| C13 | R7 | positive | `cargo test -p studio-core --release --locked --test import symlink_copied_as_file` (skipped on Windows if no privilege; skip is a test-change row) | copy is a regular file with link content |
| C14 | R7 | negative | `cargo test -p studio-core --release --locked --test import too_large` (sparse 257 MiB file, or size from the trait) | exact `STU022` text, nothing copied |
| C15 | R8 | negative | `cargo test -p lohuwika-studio --release --locked --test gui buttons_disabled_without_project` | three buttons disabled, tooltip `Open or create a project first`, chooser not called |
| C16 | R1-R7 | positive | manual: import a hand-made `.kicad_sch`, a `library.toml` folder and a `.cir`; take a screenshot of result list and tree; time limit 30 s | screenshot shows three results and tree entries |
| C17 | R8 | positive | `cargo test -p lohuwika-studio --release --locked --test gui chooser_trait_used` (fake chooser returns 2 paths) | both files imported, no native dialog opened |

## Required tests

- `import`, `kicad_sexpr`, `licence`, `gui` and all fast tests.

## Done when

- All checks and required tests pass. S1 stays open.
