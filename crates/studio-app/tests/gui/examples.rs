// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Examples menu and product acceptance (studio#011): Help, Examples,
//! "ESP32-S3 demo", Run. The failures use `fake-emu` and `fake-engine` as
//! processes; `needs_real_programs_*` uses LoHuWiKa and lohuwika-emu.

use std::ffi::OsString;
use std::time::{Duration, Instant};

use cpu_time::ThreadTime;
use egui_kittest::kittest::Queryable as _;
use lohuwika_studio::{App, EXAMPLES_MENU, NO_UART, UART_HEADING};
use studio_core::{
    CliProber, CliRunner, Compat, CompatCheck, Example, copy_example, events_path, list_examples,
    read_case_firmware, serve_args, write_case_firmware,
};

use super::firmware::fake_program;
use super::*;

/// CPU time of one frame while a run goes or fails (R5).
const FRAME_LIMIT: Duration = Duration::from_millis(100);
/// Longest time a frame may wait for something.
const FRAME_WALL_LIMIT: Duration = Duration::from_secs(1);
/// Time after which no process may be left (R5).
const GONE_LIMIT: Duration = Duration::from_secs(3);
/// The engine waits this long for an answer of the emulator.
const REPLY_TIMEOUT_MS: u64 = 1500;

const DEMO: &str = "ESP32-S3 demo";
const HANG: &str = "firmware simulation stopped: error E1022: endpoint u1: no reply within 1500 ms";
const EMU_NOT_FOUND: &str = "error STU080: lohuwika-emu not found. Firmware simulation is not \
                             available; circuit simulation still works.";

/// Installed programs: `examples/`, `emu/` with its package, user folder.
struct Installed {
    dir: tempfile::TempDir,
}

impl Installed {
    /// Fakes linked into own folders; the demo runs 10 steps.
    fn new() -> Self {
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let installed = Self { dir };
        let demo = installed.path("examples").join("esp32-demo");
        fs::create_dir_all(&demo).unwrap();
        fs::write(demo.join("circuit.cir"), "ok\n").unwrap();
        let pins = format!(
            "[[endpoint]]\nname = \"u1\"\naddress = \"tcp:127.0.0.1:4000\"\n\
             timeout_ms = {REPLY_TIMEOUT_MS}\n"
        );
        fs::write(demo.join("cosim.toml"), pins).unwrap();
        fs::create_dir(installed.path("user")).unwrap();
        let image = installed.image();
        fs::create_dir_all(image.parent().unwrap()).unwrap();
        fs::write(&image, "image").unwrap();
        for name in ["fake-emu", "fake-engine"] {
            let fake = fake_program(name);
            let link = installed.program(name);
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            fs::hard_link(&fake, &link).unwrap();
        }
        installed.script("");
        installed
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn program(&self, name: &str) -> PathBuf {
        let folder = if name == "fake-emu" { "emu" } else { "engine" };
        self.path(folder)
            .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
    }

    fn image(&self) -> PathBuf {
        self.path("emu")
            .join("examples")
            .join("esp32s3")
            .join("demo.bin")
    }

    /// What the emulator does from now on; it always writes `tick.txt`.
    fn script(&self, commands: &str) {
        let tick = self.path("tick.txt");
        let _ = fs::remove_file(&tick);
        fs::write(
            self.path("emu").join("fake-emu.txt"),
            format!("tick {}\n{commands}", tick.display()),
        )
        .unwrap();
    }

    /// Size of `tick.txt`: 0 when the emulator never ran.
    fn ticks(&self) -> u64 {
        fs::metadata(self.path("tick.txt")).map_or(0, |m| m.len())
    }

    /// The emulator does not write any more within [`GONE_LIMIT`].
    fn assert_no_process(&self) {
        let start = Instant::now();
        loop {
            let before = self.ticks();
            std::thread::sleep(Duration::from_millis(200));
            if self.ticks() == before {
                return;
            }
            assert!(start.elapsed() < GONE_LIMIT, "lohuwika-emu still running");
        }
    }

    fn harness(&self, emu: Option<&Path>) -> Harness<'static, App> {
        let examples = list_examples(&self.path("examples"));
        window(
            &self.path("user"),
            &self.program("fake-engine"),
            emu,
            examples,
        )
    }
}

/// Window with the real process runner.
fn window(
    user: &Path,
    engine: &Path,
    emu: Option<&Path>,
    examples: Vec<Example>,
) -> Harness<'static, App> {
    let env = emu.map(|emu| emu.as_os_str().to_owned());
    let runner =
        CliRunner::with_lookup(Some(engine.to_path_buf()), None, None).with_emu(env.clone());
    let prober =
        CliProber::with_lookup(Some(engine.to_path_buf()), None, env, Some(OsString::new()));
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(user.to_path_buf()),
        }),
        None,
        None,
        Box::new(runner),
    )
    .with_compat_check(CompatCheck::new(Compat::CURRENT, Arc::new(prober)))
    .with_emu_program(emu.map(Path::to_path_buf))
    .with_examples(Ok(examples));
    let mut harness = Harness::builder()
        .with_size(eframe::egui::vec2(1400.0, 1400.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.step();
    harness
}

/// Clicks a button and draws some frames; never waits for a run.
fn press(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    for _ in 0..3 {
        harness.step();
    }
}

fn open_demo(harness: &mut Harness<'_, App>) {
    press(harness, "Help");
    press(harness, EXAMPLES_MENU);
    press(harness, DEMO);
    // The firmware fields read the target list on their own thread: a test
    // that takes lohuwika-emu away would else meet it there too.
    let start = Instant::now();
    while harness.state().firmware().targets().is_loading() {
        assert!(start.elapsed() < Duration::from_secs(20), "no target list");
        std::thread::sleep(Duration::from_millis(10));
        harness.step();
    }
}

fn project_dir(harness: &Harness<'_, App>) -> PathBuf {
    let project = harness.state().workspace().project().unwrap();
    project.dir().to_path_buf()
}

/// Presses Run and draws frames until the run ends. Every frame is short.
fn run_to_end(harness: &mut Harness<'_, App>, limit: Duration) -> RunEvent {
    press(harness, "Run");
    let start = Instant::now();
    while harness.state().run().is_running() {
        assert!(start.elapsed() < limit, "run did not end");
        let (wall, cpu) = (Instant::now(), ThreadTime::now());
        harness.step();
        assert!(cpu.elapsed() < FRAME_LIMIT, "{:?}", cpu.elapsed());
        assert!(wall.elapsed() < FRAME_WALL_LIMIT, "{:?}", wall.elapsed());
        std::thread::sleep(Duration::from_millis(10));
    }
    for _ in 0..3 {
        harness.step();
    }
    harness.state().run().state().clone()
}

/// C13: a run as if nothing had happened, in the same window.
fn assert_runs(installed: &Installed, harness: &mut Harness<'_, App>) {
    let end = run_to_end(harness, Duration::from_secs(20));
    assert!(matches!(end, RunEvent::Finished { .. }), "{end:?}");
    assert!(installed.ticks() > 0);
    installed.assert_no_process();
}

/// C1, C2: the menu makes a project copy; the case is selected, so one click
/// on Run is enough (R3). The original stays.
#[test]
fn examples_menu_opens_a_copy() {
    let installed = Installed::new();
    let original = installed.path("examples").join("esp32-demo");
    let read = |name: &str| fs::read(original.join(name)).unwrap();
    let before = (read("circuit.cir"), read("cosim.toml"));
    let mut harness = installed.harness(Some(&installed.program("fake-emu")));
    open_demo(&mut harness);
    let dir = project_dir(&harness);
    assert_eq!(dir, installed.path("user").join("esp32-demo"));
    let firmware = read_case_firmware(&dir, "circuit.cir").unwrap().unwrap();
    assert_eq!(firmware.file, installed.image());
    assert_runs(&installed, &mut harness);
    assert_eq!((read("circuit.cir"), read("cosim.toml")), before);
    assert_eq!(fs::read_dir(&original).unwrap().count(), 2);
}

/// Cancelled folder dialog: nothing happens.
#[test]
fn examples_cancel_changes_nothing() {
    let installed = Installed::new();
    let examples = list_examples(&installed.path("examples"));
    let app = App::new(
        Box::new(FakeDialog { answer: None }),
        None,
        None,
        Box::new(FakeRunner::new(Arc::default())),
    )
    .with_examples(Ok(examples));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    open_demo(&mut harness);
    assert!(harness.state().workspace().project().is_none());
    assert_eq!(harness.state().workspace().error(), None);
}

/// C10: no examples: `STU100`, the entry is disabled.
#[test]
fn examples_missing_stu100() {
    let installed = Installed::new();
    let path = installed.path("none").join("examples");
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(installed.path("user")),
        }),
        None,
        None,
        Box::new(FakeRunner::new(Arc::default())),
    )
    .with_examples(Err(Error::ExamplesNotFound { path: path.clone() }));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    press(&mut harness, "Help");
    harness.get_by_label(&format!(
        "error STU100: examples not found next to lohuwika ({})",
        path.display()
    ));
    let entry = harness.get_by_role_and_label(Role::Button, EXAMPLES_MENU);
    assert!(entry.accesskit_node().is_disabled());
}

/// C11: the firmware is not in the package: `STU101`, no process starts. With
/// the file there, the same project runs.
#[test]
fn examples_firmware_missing_stu101() {
    let installed = Installed::new();
    fs::remove_file(installed.image()).unwrap();
    let mut harness = installed.harness(Some(&installed.program("fake-emu")));
    open_demo(&mut harness);
    press(&mut harness, "Run");
    harness.get_by_label(&format!(
        "error STU101: example firmware {} not found; install lohuwika-emu with examples",
        installed.image().display()
    ));
    assert_eq!(harness.state().run().state(), &RunEvent::Idle);
    assert_eq!(installed.ticks(), 0);
    let results = project_dir(&harness).join("results");
    assert_eq!(fs::read_dir(results).unwrap().count(), 0);
    fs::write(installed.image(), "image").unwrap();
    assert_runs(&installed, &mut harness);
}

/// C6, C13: no lohuwika-emu.
#[test]
fn acceptance_emu_missing_stu080() {
    let installed = Installed::new();
    let emu = installed.program("fake-emu");
    let away = emu.with_file_name("away");
    let mut harness = installed.harness(Some(&emu));
    open_demo(&mut harness);
    fs::rename(&emu, &away).unwrap();
    press(&mut harness, "Run");
    assert_eq!(harness.state().run().state(), &RunEvent::Idle);
    harness.get_by_label(EMU_NOT_FOUND);
    assert_eq!(installed.ticks(), 0);
    fs::rename(&away, &emu).unwrap();
    assert_runs(&installed, &mut harness);
}

/// C7, C13: lohuwika-emu speaks another protocol.
#[test]
fn acceptance_wrong_protocol_stu081() {
    let installed = Installed::new();
    let mut harness = installed.harness(Some(&installed.program("fake-emu")));
    open_demo(&mut harness);
    let version = installed.path("emu").join("fake-version.txt");
    fs::write(
        &version,
        "---\n{\"name\":\"lohuwika-emu\",\"version\":\"0.9.0\",\"protocol\":{\"min\":99,\"max\":99}}\n",
    )
    .unwrap();
    press(&mut harness, "Run");
    harness
        .get_by_label("error STU081: lohuwika-emu 0.9.0 uses protocol 99; this Studio needs 0.x.");
    assert_eq!(harness.state().run().state(), &RunEvent::Idle);
    assert_eq!(installed.ticks(), 0);
    fs::remove_file(&version).unwrap();
    assert_runs(&installed, &mut harness);
}

/// Run that ends as `Partial` with `text`; the curve up to the stop is shown.
fn assert_stopped(installed: &Installed, harness: &mut Harness<'_, App>, text: &str) {
    let end = run_to_end(harness, Duration::from_secs(10));
    let RunEvent::Partial { result, error } = end else {
        panic!("{end:?}");
    };
    assert_eq!(error.code(), "STU083");
    assert_eq!(error.to_string(), text);
    let name = result.file_name().unwrap().to_string_lossy().into_owned();
    harness.get_by_label(&format!("Partial: {name} (error STU083: {text})"));
    let waveform = harness.state().waveform();
    assert_eq!(waveform.file(), Some(result.as_path()));
    assert!(waveform.waveform().is_some_and(|w| !w.is_empty()));
    installed.assert_no_process();
}

/// C8, C13: the emulator ends in the middle of the run.
#[test]
fn acceptance_emu_crash_stu083() {
    let installed = Installed::new();
    installed.script("exit-at 5\n");
    let mut harness = installed.harness(Some(&installed.program("fake-emu")));
    open_demo(&mut harness);
    assert_stopped(
        &installed,
        &mut harness,
        "firmware simulation stopped: error E1023: endpoint u1 stopped: done",
    );
    installed.script("");
    assert_runs(&installed, &mut harness);
}

/// C9, C13: the emulator does not answer any more.
#[test]
fn acceptance_emu_hangs_stu083() {
    let installed = Installed::new();
    installed.script("hang-at 5\n");
    let mut harness = installed.harness(Some(&installed.program("fake-emu")));
    open_demo(&mut harness);
    assert_stopped(&installed, &mut harness, HANG);
    installed.script("");
    assert_runs(&installed, &mut harness);
}

/// First difference of two files, by line; `None`: the same bytes.
fn first_difference(a: &[u8], b: &[u8]) -> Option<usize> {
    if a == b {
        return None;
    }
    let lines = |bytes: &[u8]| -> Vec<Vec<u8>> {
        bytes.split(|b| *b == b'\n').map(<[u8]>::to_vec).collect()
    };
    let (a, b) = (lines(a), lines(b));
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    Some(same + 1)
}

/// C5: one changed sample is found.
#[test]
fn acceptance_compare_finds_one_sample() {
    let csv = b"time,v(a)\n0,1\n1,2.5\n2,3\n";
    assert_eq!(first_difference(csv, csv), None);
    let changed = b"time,v(a)\n0,1\n1,2.6\n2,3\n";
    assert_eq!(first_difference(csv, changed), Some(3));
    assert_eq!(first_difference(csv, &csv[..csv.len() - 4]), Some(4));
}

/// C3, C4, C12 with LoHuWiKa and lohuwika-emu. Needs `LOHUWIKA_BIN`,
/// `LOHUWIKA_EMU_BIN` (package or checkout with emulators and example
/// firmware) and `LOHUWIKA_REPO` (examples). Fails without them.
mod speed_slow {
    use std::io::{BufRead as _, BufReader};
    use std::process::{Command, Stdio};

    use super::*;

    fn var(name: &str) -> PathBuf {
        PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("setup: {name} not set")))
    }

    fn labels(harness: &Harness<'_, App>) -> Vec<String> {
        let rows = harness.state().waveform().pin_rows();
        rows.iter().map(|(label, _)| label.clone()).collect()
    }

    fn result_of(end: RunEvent) -> PathBuf {
        let RunEvent::Finished { result } = end else {
            panic!("{end:?}");
        };
        result
    }

    /// The run of the example README: emulator by hand, then `lohuwika run`.
    fn cli_run(example: &Example, firmware: &Path, out: &Path) {
        let mut emu = Command::new(var("LOHUWIKA_EMU_BIN"))
            .args(serve_args("esp32s3", firmware))
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(emu.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = line.trim().strip_prefix("listening on ").unwrap();
        let cosim = fs::read_to_string(example.dir.join("cosim.toml")).unwrap();
        let cosim = cosim.replace("tcp:127.0.0.1:4000", address);
        fs::write(out.join("cosim.toml"), cosim).unwrap();
        let status = Command::new(var("LOHUWIKA_BIN"))
            .arg("run")
            .arg(example.dir.join("circuit.cir"))
            .arg("--cosim")
            .arg(out.join("cosim.toml"))
            .arg("--events")
            .arg(out.join("events.jsonl"))
            .arg("-o")
            .arg(out.join("cli.csv"))
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "CLI run failed: {status}");
        let start = Instant::now();
        while emu.try_wait().unwrap().is_none() {
            assert!(start.elapsed() < Duration::from_secs(5), "emu still runs");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn demo() -> Example {
        let list = list_examples(&var("LOHUWIKA_REPO").join("examples"));
        list.into_iter().find(|e| e.label == DEMO).unwrap()
    }

    /// C3: one click on Run after the menu: curve of the LED net, pins, UART.
    /// C4: result and events as the CLI run, byte for byte.
    #[test]
    #[ignore = "needs LOHUWIKA_BIN, LOHUWIKA_EMU_BIN, LOHUWIKA_REPO"]
    fn needs_real_programs_acceptance() {
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let (engine, emu) = (var("LOHUWIKA_BIN"), var("LOHUWIKA_EMU_BIN"));
        let mut harness = window(dir.path(), &engine, Some(&emu), vec![demo()]);
        open_demo(&mut harness);
        let project = project_dir(&harness);
        let result = result_of(run_to_end(&mut harness, Duration::from_secs(60)));
        let waveform = harness.state().waveform();
        assert_eq!(waveform.file(), Some(result.as_path()));
        assert_eq!((waveform.error(), waveform.events_error()), (None, None));
        let wave = waveform.waveform().unwrap();
        let led = wave.signals.iter().position(|s| s.name == "v(gpio2)");
        let led = led.unwrap();
        assert!(waveform.shown()[led], "the curve of the LED net is on");
        let high = wave.signals[led]
            .values
            .iter()
            .fold(0.0_f64, |m, v| m.max(*v));
        assert!(high > 3.0, "{high}");
        assert_eq!(labels(&harness), ["GPIO2 (gpio2)", "GPIO4 (btn)"]);
        let events = waveform.pin_events();
        let ticks = events
            .lines
            .iter()
            .filter(|l| l.text().starts_with("tick "));
        assert!(ticks.count() >= 1);
        harness.get_by_label(UART_HEADING);

        let firmware = read_case_firmware(&project, "circuit.cir")
            .unwrap()
            .unwrap();
        cli_run(&demo(), &firmware.file, dir.path());
        let read = |path: &Path| fs::read(path).unwrap();
        let cli = read(&dir.path().join("cli.csv"));
        assert_eq!(first_difference(&read(&result), &cli), None);
        let cli = read(&dir.path().join("events.jsonl"));
        assert_eq!(first_difference(&read(&events_path(&result)), &cli), None);
    }

    /// C12: firmware `blink`: curves and pins as before. The boot ROM of the
    /// chip still writes to UART0; without its pin in the pin map there is no
    /// UART data, and the console says it.
    #[test]
    #[ignore = "needs LOHUWIKA_BIN, LOHUWIKA_EMU_BIN, LOHUWIKA_REPO"]
    fn needs_real_programs_firmware_without_uart() {
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let (engine, emu) = (var("LOHUWIKA_BIN"), var("LOHUWIKA_EMU_BIN"));
        let project = copy_example(&demo(), dir.path(), Some(&emu)).unwrap();
        let mut firmware = read_case_firmware(project.dir(), "circuit.cir")
            .unwrap()
            .unwrap();
        firmware.file.set_file_name("blink.bin");
        write_case_firmware(project.dir(), "circuit.cir", Some(&firmware)).unwrap();
        let map = fs::read_to_string(project.dir().join("cosim.toml")).unwrap();
        let blocks: Vec<&str> = map.split("[[endpoint.pin]]").collect();
        let without: Vec<&str> = blocks
            .iter()
            .copied()
            .filter(|block| !block.contains("\"GPIO43\""))
            .collect();
        assert_eq!(without.len() + 1, blocks.len());
        for uart in [true, false] {
            if !uart {
                let map = without.join("[[endpoint.pin]]");
                fs::write(project.dir().join("cosim.toml"), map).unwrap();
            }
            let mut harness = window(project.dir(), &engine, Some(&emu), Vec::new());
            press(&mut harness, "Open project");
            press(&mut harness, "circuit.cir");
            result_of(run_to_end(&mut harness, Duration::from_secs(60)));
            let waveform = harness.state().waveform();
            assert_eq!(waveform.events_error(), None);
            assert!(waveform.shown().contains(&true));
            assert_eq!(labels(&harness), ["GPIO2 (gpio2)", "GPIO4 (btn)"]);
            let lines: Vec<String> = waveform
                .pin_events()
                .lines
                .iter()
                .map(studio_core::UartLine::text)
                .collect();
            if uart {
                assert!(lines[0].starts_with("ESP-ROM:esp32s3"), "{lines:?}");
                assert!(!lines.iter().any(|l| l.starts_with("tick")), "{lines:?}");
            } else {
                assert!(lines.is_empty(), "{lines:?}");
            }
            assert_eq!(harness.query_by_label(NO_UART).is_some(), !uart);
        }
    }
}
