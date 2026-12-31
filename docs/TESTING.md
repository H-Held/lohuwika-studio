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

## Full run

All tests, all time classes, same verdict as CI (studio#040):

```sh
scripts/full-test.sh -j 4
```

- Step 1: all tests except `speed_slow`, in parallel (CI step "Test").
- Step 2: the `speed_slow` tests alone, `--test-threads=1` (CI step "Test
  (wall time, alone)"). See [Waveform redraw time](#waveform-redraw-time).
- Step 3: `scripts/check-skips.sh --list`: no silent skip, and every test of
  `cargo test -- --list` has a result line. A run that leaves out a test
  fails with `missing test in full run: <test>`.
  Output of other tests on the same line does not hide a result: text before
  `test <name> ... `, after the result word, or between `... ` and the
  result word (which may then start a later line) (studio#059). Tests of
  the script: `crates/studio-core/tests/check_skips.rs` (Unix).
- Any red step: run red (`full run: FAILED`). No retry, no second try of the
  wall-time test. Logs: `$FULL_TEST_LOGS` or a new folder in `$TMPDIR`.
- `cargo test --workspace --release --locked` alone runs the wall-time test
  next to all other tests. Under load it fails although the code is fine
  (studio#021, 006: median 19.7 and 21.2 ms at load 8 and 15). Use the script.
- As root the skip check fails as in CI (`silent skip in CI: ...`).

No workspace on the branch: no code tests exist. Run the checks in `eval.md`.

## Set a time class

- Put the test into a module `speed_medium` or `speed_slow`. Fast tests: normal.
- Measure first: release build, median of 3 runs. Note the times in
  `PROGRESS.md`. A wrong class is test manipulation.

## Waveform redraw time

studio#029, 008 C4: 20 signals x 1e6 points, frame and tessellation under
16 ms, median of 50 frames. Two tests in
`crates/studio-app/tests/gui/waveform.rs`:

- `speed_medium::waveform_redraw_20_signals_1e6_points`: CPU time of the
  drawing thread (crate `cpu-time`). Stable on a busy machine. Windows
  (`GetThreadTimes`, tick about 15.6 ms): mean of the 50 frames checked as
  well.
- `speed_slow::waveform_redraw_wall_time`: wall time, what the user feels.
  Fails when other work shares the CPU. [Full run](#full-run) step 2 runs it
  alone. By hand:

```sh
cargo test --release --locked -p lohuwika-studio --test gui -- speed_slow::waveform_redraw_wall_time --test-threads=1
```

## Progress frame time

studio#058, 005 C11: 100 progress lines in 1 s, each frame under 50 ms. Two
tests in `crates/studio-app/tests/gui/progress.rs`:

- `progress::progress_rate`: CPU time of the GUI thread (crate `cpu-time`),
  as the waveform test above. Stable on a busy machine.
- `progress::speed_slow::progress_rate_wall_time`: wall time; it also sees a
  frame that blocks without using CPU. [Full run](#full-run) step 2 runs it
  alone. The CI step "Test (wall time, alone)" names only the waveform test
  so far (`.github/` is protected): CI does not run it yet.

## Tests with the real LoHuWiKa

`crates/studio-core/tests/library.rs` has one `#[ignore]` test against the
real `lohuwika-libcheck` and `library/` (studio#018). Run by hand after an
LoHuWiKa update:

```sh
LOHUWIKA_REPO=<LoHuWiKa checkout> LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test library -- --ignored
```

`crates/studio-core/tests/project_tests.rs` has two `#[ignore]` tests.
`needs_engine_test_verdicts` (studio#019): Studio's verdicts (one call per
test) must equal one `lohuwika test <file> --json` of all tests. Needs a
LoHuWiKa build with `lohuwika test` (LoHuWiKa#141, on LoHuWiKa `dev` since
2026-12-14). `needs_engine_devices_test_passes` (studio#046): the fan-board
project with devices (LoHuWiKa#335) passes, with the `library/` of the
checkout as `--library`. Both fail without `LOHUWIKA_BIN`.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test project_tests -- --ignored
```

`crates/studio-core/tests/threads.rs` has one `#[ignore]` test
`needs_engine_threads` (studio#006): a run with `--threads 2` gives the same
bytes as one with `--threads auto`. Needs a LoHuWiKa build with LoHuWiKa#008.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test threads -- --ignored
```

## Stimulus editor with the real LoHuWiKa

`crates/studio-core/tests/stimuli.rs` has two `#[ignore]` tests (studio#020):
`needs_engine_stimulus_field_errors` and `needs_engine_sweep_and_tolerance`.
They check the field errors of the real `lohuwika check-project --json`
(LoHuWiKa#335): E0269 at a ramp, E1534 at a sweep step, E1500 for an unknown
key that does not block saving. Need `LOHUWIKA_BIN` and `LOHUWIKA_REPO` (for
`library/`); fail without them.

```sh
LOHUWIKA_REPO=<LoHuWiKa checkout> LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test stimuli -- --ignored
```

## Progress with the real LoHuWiKa

`crates/studio-core/tests/progress.rs` has one `#[ignore]` test
`needs_engine_progress` (studio#005 C10): a run of `tests/data/rc.cir` must
give `start` first and `done` with `ok` last, no problem line and 100 %.
Needs a LoHuWiKa build with `--progress=json` (LoHuWiKa#019); fails without
`LOHUWIKA_BIN`.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test progress -- --ignored
```

## Report with the real LoHuWiKa

`crates/studio-core/tests/report.rs` has one `#[ignore]` test
`needs_engine_report` (studio#021): list, export and `--watch` of the real
`lohuwika report` (LoHuWiKa#096) in a Studio project; a rerun after a limit
change must give a new `report: regenerated` line, off within 2 s. Fails
without `LOHUWIKA_BIN`.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test report -- --ignored
```

## Live edit with the real LoHuWiKa

`crates/studio-core/tests/live_edit.rs` has one `#[ignore]` test
`needs_engine_live_edit` (studio#012): RC low-pass, R1 from 1k to 2k at 5 ms;
the curve must follow the formula with the new time constant. Fails without
`LOHUWIKA_BIN`.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test live_edit -- --ignored
```

## Live layout with the real LoHuWiKa

`crates/studio-core/tests/live_layout.rs` has one `#[ignore]` test
`needs_engine_live_board` (studio#041): attaches to `lohuwika live` of
`tests/data/live/layout.kicad_pcb`, moves a part, saves half a file, then the
first board. Fails without `LOHUWIKA_BIN`. `layout.jsonl` is the output of the
real program for these steps (LoHuWiKa#113, 2026-12-31; `--mc 20 --seed 1`),
replayed by the other tests; its temporary folder was cut from one path.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test live_layout -- --ignored
```

## Live Monte Carlo with the real LoHuWiKa

`crates/studio-core/tests/live.rs` has one `#[ignore]` test
`needs_engine_live` (studio#022): 50 runs of `tests/data/live/rc-mc.cir`
with `--live stdout` must end `Finished` with 50 of 50 runs in every
histogram, and the rerun of the worst run must give its CSV. Needs a
LoHuWiKa build with `--live` (LoHuWiKa#112); fails without `LOHUWIKA_BIN`.
`tests/data/live/mc200.jsonl` is the output of the real
`lohuwika run --mc 200 --seed 7 --live stdout tests/data/live/rc-mc.cir`
(2026-12-26), replayed by the other tests.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
  cargo test --release -p studio-core --test live -- --ignored
```

## Version check with the real programs

`crates/studio-core/tests/probe.rs` has one `#[ignore]` test
`needs_real_programs` (studio#007 C13): both programs must be `Compatible`, and
the versions Studio shows must equal their own `--version --json`. Fails
without the variables.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
LOHUWIKA_EMU_BIN=<lohuwika-emu checkout>/target/release/lohuwika-emu \
  cargo test --release -p studio-core --test probe -- --ignored
```

The other probe tests use the helpers `fake-engine` and `fake-emu`
(`src/fake_version.rs`). `speed_medium::timeout_after_5_s_and_killed` and
`speed_medium::slow_but_valid_after_3_s` take 5 s and 3 s.

## Real engine in CI

studio#032. Job `engine` in `.github/workflows/rust.yml` (Linux) runs every
`#[ignore]` test of `studio-core` against LoHuWiKa `dev`. Only exception:
`probe.rs` `needs_real_programs`, which also needs lohuwika-emu.

- Checks out `H-Held/lohuwika` branch `dev` into `lohuwika/` and builds
  `lohuwika` and `lohuwika-libcheck` (release, `--locked`).
- Sets `LOHUWIKA_REPO` (the checkout, for `library/`) and `LOHUWIKA_BIN`
  (`lohuwika/target/release/lohuwika`; `lohuwika-libcheck` is found next to it).
- Runs `cargo test --release --locked -p studio-core --tests -- --ignored
  --skip needs_real_programs`. On 2026-12-26: 8 tests (`library.rs`,
  `live.rs`, `project_tests.rs`, `run.rs`, `report.rs`, `threads.rs` 1 each,
  `run_report.rs` 2).
- Fails unless the number of passed tests equals the number of `#[ignore]`
  lines in `crates/studio-core/tests/*.rs` without `probe.rs`. So a new ignored
  test runs here without a change of the job, and a filter mistake cannot give
  a green job.
- Engine build fails: job red. LoHuWiKa `dev` breaks a studio test: job red,
  bug ticket in the repository at fault (example: studio#033).

Same run locally: the cargo test command above with `LOHUWIKA_REPO` and
`LOHUWIKA_BIN` set to one LoHuWiKa checkout.

## No silent skips in CI

Read-only tests skip as root (studio#023): `skipped: file writable (root?)`.
Locally that stays allowed. In CI it is an error (Henry, 2026-12-21).

- The Linux `test` job runs the workspace tests with `--show-output` and passes
  the log to `scripts/check-skips.sh` (step "No silent skips (Linux)"). So every
  test with such a skip is covered, also new ones.
- The script fails with `silent skip in CI: <test>` for every line with
  `skipped: ` and `writable (root?)`. It also fails when the log has no
  `test result:` line (no test ran).
- So CI must never run the tests as root.

```sh
cargo test --workspace --release --locked -- --skip speed_slow --show-output | tee test.log
scripts/check-skips.sh test.log
```

## Pictures in docs/img

studio#013. `docs/img/waveform.png`, `editor.png`, `about.png` (1600 x 1000) and
`social-preview.png` (1280 x 640) come from the real app in an `egui_kittest`
harness, drawn by `SoftwareRenderer` (`crates/studio-app/src/screenshot.rs`):
CPU only, no GPU, light theme, built-in fonts, fixed project and result names.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika scripts/screenshots.sh
```

- Runs `lohuwika run crates/studio-app/examples/buck-12v-to-5v.cir` (copy of
  LoHuWiKa `examples/buck-12v-to-5v/circuit.cir`, LoHuWiKa#059) into
  `target/screenshots/buck.csv`. Without `LOHUWIKA_BIN` it uses an existing
  result; none: `screenshot: run the buck example first (<path> missing)`.
- Renders twice; the files must be byte-identical (`--check`: only this).
  Then copies to `docs/img`.
- `crates/studio-app/tests/images.rs` checks sizes, at most 500 KB per PNG,
  README links and alt texts (no GPU, fast).
- Pictures change with the LoHuWiKa result and the GUI: run again after GUI
  changes and commit the new pictures.

## Firmware run with the real programs

`crates/studio-core/tests/probe.rs` has the `#[ignore]` test
`firmware_demo::speed_medium::needs_real_programs_esp32_demo` (studio#009 C9).
It needs lohuwika-emu, so it sits next to `needs_real_programs` and the CI
engine job skips it by that name. Studio runs the
ESP32-S3 demo of LoHuWiKa `examples/esp32-demo` with the real programs; result
CSV and events must equal the CLI run of the example README byte for byte.
lohuwika-emu must find its emulators (package layout: `emulators/` next to the
program, e.g. a link `target/release/emulators` to `downloads`). Fails without
the variables.

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
LOHUWIKA_REPO=<LoHuWiKa checkout> \
LOHUWIKA_EMU_BIN=<lohuwika-emu checkout>/target/release/lohuwika-emu \
LOHUWIKA_EMU_FIRMWARE=<lohuwika-emu checkout>/downloads/examples/esp32s3/demo.bin \
  cargo test --release -p studio-core --test probe -- --ignored
```

The tests of `cosim.rs` use `fake-emu` (`serve`, `list-targets`) and
`fake-engine run --cosim`; see their file comments. `speed_medium` holds the
tests that wait for the 5 s start limit or the 2 s end grace.

## Product acceptance

studio#011. `studio-app/tests/gui/examples.rs`: the failures of the acceptance
(`STU080`, `STU081`, `STU083`) with the fakes in every run; the example itself
with the real programs by hand:

```sh
LOHUWIKA_BIN=<LoHuWiKa checkout>/target/release/lohuwika \
LOHUWIKA_REPO=<LoHuWiKa checkout> \
LOHUWIKA_EMU_BIN=<lohuwika-emu checkout>/target/release/lohuwika-emu \
cargo test --release --locked -p lohuwika-studio --test gui -- --ignored needs_real
```

lohuwika-emu needs its emulators and the example firmware (`examples/` of the
package or `downloads/examples/` of a checkout). The two tests take about 5 s.
Studio's result and events must equal the run of `lohuwika run` byte for byte.
