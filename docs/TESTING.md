# Testing

Rules and time classes: [WORKFLOW.md](WORKFLOW.md#tests). Run commands from the
repository root. They apply as soon as the branch contains the Cargo workspace
(`Cargo.toml`).

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --release --locked
cargo deny check
```

Fast: `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow`

No workspace on the branch: no code tests exist. Run the checks in `eval.md`.

## Set a time class

- Put the test into a module `speed_medium` or `speed_slow`. Fast tests: normal.
- Measure first: release build, median of 3 runs. Note the times in
  `PROGRESS.md`. A wrong class is test manipulation.

## Tests with the real MSpice

`crates/studio-core/tests/library.rs` has one `#[ignore]` test against the
real `mspice-libcheck` and `library/` (studio#018). Run by hand after an
MSpice update:

```sh
MSPICE_REPO=<MSpice checkout> MSPICE_BIN=<MSpice checkout>/target/release/mspice \
  cargo test --release -p studio-core --test library -- --ignored
```

`crates/studio-core/tests/project_tests.rs` has one `#[ignore]` test
`needs_engine_test_verdicts` (studio#019): Studio's verdicts must equal
`mspice test <file> --json`. Needs `mspice test` (MSpice INT-09, not on
MSpice `dev` on 2026-12-14); until then it fails.

```sh
MSPICE_BIN=<MSpice checkout>/target/release/mspice \
  cargo test --release -p studio-core --test project_tests -- --ignored
```

## Pictures in docs/img

studio#013. `docs/img/waveform.png`, `editor.png`, `about.png` (1600 x 1000) and
`social-preview.png` (1280 x 640) come from the real app in an `egui_kittest`
harness, drawn by `SoftwareRenderer` (`crates/studio-app/src/screenshot.rs`):
CPU only, no GPU, light theme, built-in fonts, fixed project and result names.

```sh
MSPICE_BIN=<MSpice checkout>/target/release/mspice scripts/screenshots.sh
```

- Runs `mspice run crates/studio-app/examples/buck-12v-to-5v.cir` (copy of
  MSpice `examples/buck-12v-to-5v/circuit.cir`, MSpice#059) into
  `target/screenshots/buck.csv`. Without `MSPICE_BIN` it uses an existing
  result; none: `screenshot: run the buck example first (<path> missing)`.
- Renders twice; the files must be byte-identical (`--check`: only this).
  Then copies to `docs/img`.
- `crates/studio-app/tests/images.rs` checks sizes, at most 500 KB per PNG,
  README links and alt texts (no GPU, fast).
- Pictures change with the MSpice result and the GUI: run again after GUI
  changes and commit the new pictures.
