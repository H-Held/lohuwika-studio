// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#009: firmware co-simulation. Process handling with the test
//! helpers `fake-emu` (`serve`, `list-targets`) and `fake-engine` (`run
//! --cosim`); see their file comments.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use studio_core::{
    CaseFirmware, CliProber, CliRunner, Compat, CompatCheck, EMU_START_TIMEOUT, Error, LISTEN_ANY,
    PROJECT_FILE, Project, RunControl, RunEvent, RunRequest, Runner, TargetList, cosim_path,
    cosim_toml, events_path, firmware_stop_line, list_targets, parse_targets, read_case_firmware,
    results, serve_args, write_case_firmware,
};
use tempfile::TempDir;

const FAKE_ENGINE: &str = env!("CARGO_BIN_EXE_fake-engine");
const FAKE_EMU: &str = env!("CARGO_BIN_EXE_fake-emu");

/// Hard link of `fake` in a new folder (as in `tests/probe.rs`: a copy can
/// fail with ETXTBSY), with `fake-emu.txt` and `fake-version.txt`.
fn fake(fake: &str, emu_script: &str, version_script: Option<&str>) -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let program = dir.path().join(Path::new(fake).file_name().unwrap());
    fs::hard_link(fake, &program).unwrap();
    fs::write(dir.path().join("fake-emu.txt"), emu_script).unwrap();
    if let Some(script) = version_script {
        fs::write(dir.path().join("fake-version.txt"), script).unwrap();
    }
    (dir, program)
}

/// Project-like folder with `cases/`, `results/`, a case and a firmware file.
struct Folder {
    dir: TempDir,
}

impl Folder {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("cases")).unwrap();
        fs::create_dir(dir.path().join("results")).unwrap();
        fs::write(dir.path().join("cases").join("board.cir"), "ok\n").unwrap();
        fs::write(dir.path().join("blink.elf"), "ELF").unwrap();
        Self { dir }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn case(&self) -> PathBuf {
        self.path("cases").join("board.cir")
    }

    fn request(&self) -> RunRequest {
        RunRequest {
            case: self.case(),
            results_dir: self.path("results"),
        }
    }

    /// Pin map with the fake engine's argument log and `timeout_ms`.
    fn pins(&self, timeout_ms: u32) -> PathBuf {
        let path = self.path("pins.toml");
        let log = self.path("engine-args.txt");
        fs::write(
            &path,
            format!(
                "fake_args_log = {log:?}\n\n[[endpoint]]\nname = \"u1\"\naddress = \"tcp:127.0.0.1:1\"\ntimeout_ms = {timeout_ms}\n\n[[endpoint.pin]]\npin = \"LED\"\nnet = \"led\"\nmode = \"out\"\nv_high = 3.3\nv_low = 0.0\nr_out = 25.0\n"
            ),
        )
        .unwrap();
        path
    }

    fn firmware(&self, timeout_ms: u32) -> CaseFirmware {
        CaseFirmware {
            file: self.path("blink.elf"),
            target: "scripted".to_string(),
            pins: Some(self.pins(timeout_ms)),
        }
    }

    fn files(&self, folder: &str) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.path(folder))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

/// Emu script: log of `serve` arguments, a tick file, plus `extra`.
fn emu_script(f: &Folder, extra: &str) -> String {
    format!(
        "log {}\ntick {}\n{extra}",
        f.path("emu-args.txt").display(),
        f.path("emu-tick.txt").display()
    )
}

fn runner(emu: Option<&Path>) -> CliRunner {
    CliRunner::with_lookup(Some(PathBuf::from(FAKE_ENGINE)), None, None)
        .with_emu(emu.map(|p| p.as_os_str().to_owned()))
}

fn wait_end(runner: &mut dyn Runner, limit: Duration) -> RunEvent {
    let start = Instant::now();
    loop {
        let event = runner.poll();
        if event != RunEvent::Running {
            return event;
        }
        assert!(start.elapsed() < limit, "run did not end within {limit:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Length of `file` once it stopped growing for 200 ms, within `limit`.
fn settled_len(file: &Path, limit: Duration) -> Option<u64> {
    let start = Instant::now();
    let mut last = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    let mut since = Instant::now();
    while start.elapsed() < limit {
        std::thread::sleep(Duration::from_millis(50));
        let now = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
        if now != last {
            last = now;
            since = Instant::now();
        } else if since.elapsed() >= Duration::from_millis(200) {
            return Some(now);
        }
    }
    None
}

/// Waits until the fake emu runs: its tick file has a line.
fn wait_emu_runs(f: &Folder) {
    let start = Instant::now();
    while !fs::metadata(f.path("emu-tick.txt")).is_ok_and(|m| m.len() > 0) {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "emu did not start"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The fake emu is gone: its tick file stops growing.
fn assert_emu_gone(f: &Folder, limit: Duration) {
    let tick = f.path("emu-tick.txt");
    assert!(
        fs::metadata(&tick).is_ok_and(|m| m.len() > 0),
        "lohuwika-emu never ran"
    );
    assert!(
        settled_len(&f.path("emu-tick.txt"), limit).is_some(),
        "lohuwika-emu still running after {limit:?}"
    );
}

fn lines(path: &Path) -> Vec<Vec<String>> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect()
}

fn check_with(emu_env: Option<&Path>) -> CompatCheck {
    CompatCheck::new(
        Compat::CURRENT,
        Arc::new(CliProber::with_lookup(
            Some(PathBuf::from(FAKE_ENGINE)),
            None,
            emu_env.map(|p| p.as_os_str().to_owned()),
            Some(OsString::new()),
        )),
    )
}

/// Text of `lohuwika-emu list-targets` of emu `dev` (cli/tests/cli.rs).
const REAL_TABLE: &str = "\
id             name                      emulator   status
scripted       Scripted microcontroller  built-in   available
esp32          ESP32                     QEMU       not built
esp32s3        ESP32-S3                  QEMU       not built
atmega328p     ATmega328P                simavr     not built
stm32f4        STM32F4                   Renode     not built
stm32g0        STM32G0                   Renode     not built
rtl_verilator  RTL design                Verilator  not built
";

// C1
#[test]
fn targets_listed_exactly() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, "", None);
    let targets = list_targets(&emu).unwrap();
    let ids: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["scripted", "esp32s3", "atmega328p"]);
    assert_eq!(targets[0].name, "Scripted microcontroller");
    assert_eq!(targets[1].status, "not built");
    // The background list gives the same.
    let mut list = TargetList::default();
    list.load(Some(emu));
    let start = Instant::now();
    while list.is_loading() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
        list.poll();
    }
    assert_eq!(list.targets(), targets.as_slice());
    assert_eq!(list.error(), None);
    drop(f);
}

#[test]
fn real_table_parsed() {
    let targets = parse_targets(REAL_TABLE).unwrap();
    let ids: Vec<&str> = targets.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "scripted",
            "esp32",
            "esp32s3",
            "atmega328p",
            "stm32f4",
            "stm32g0",
            "rtl_verilator"
        ]
    );
    assert_eq!(targets[6].name, "RTL design");
    assert_eq!(targets[6].emulator, "Verilator");
    assert_eq!(targets[6].status, "not built");
}

#[test]
fn bad_table_rejected() {
    assert_eq!(
        parse_targets("usage: lohuwika-emu <command>\n"),
        Err("unexpected header 'usage: lohuwika-emu <command>'".to_string())
    );
    assert_eq!(parse_targets(""), Err("no output".to_string()));
}

// C10
#[test]
fn targets_fail_stu084() {
    let (_dir, emu) = fake(FAKE_EMU, "targets-fail error EMU006: broken setup\n", None);
    let error = list_targets(&emu).unwrap_err();
    assert_eq!(error.code(), "STU084");
    assert_eq!(
        error.to_string(),
        "cannot read targets: error EMU006: broken setup"
    );
    let mut list = TargetList::default();
    list.load(Some(emu));
    let start = Instant::now();
    while list.is_loading() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
        list.poll();
    }
    assert!(list.targets().is_empty());
    assert_eq!(list.error(), Some(&error));
    // No program: STU080.
    list.load(None);
    assert_eq!(list.error(), Some(&Error::EmuNotFound));
    assert!(list.targets().is_empty());
}

#[test]
fn serve_arguments_as_in_emu_help() {
    assert_eq!(
        serve_args("esp32s3", Path::new("demo.bin")),
        [
            "serve",
            "--target",
            "esp32s3",
            "--firmware",
            "demo.bin",
            "--listen",
            LISTEN_ANY
        ]
        .map(OsString::from)
    );
    assert_eq!(LISTEN_ANY, "tcp:127.0.0.1:0");
}

// C2, C3
#[test]
fn firmware_run_finishes_and_leaves_no_process() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, ""), None);
    let mut runner = runner(Some(&emu));
    runner.set_firmware(Some(f.firmware(10_000)));
    let handle = runner.start(f.request()).unwrap();
    assert_eq!(runner.poll(), RunEvent::Running);
    let end = wait_end(&mut runner, Duration::from_secs(20));
    assert_eq!(
        end,
        RunEvent::Finished {
            result: handle.result.clone()
        }
    );
    // Emu: target, firmware and the listen address.
    let emu_args = lines(&f.path("emu-args.txt"));
    assert_eq!(
        emu_args,
        [[
            "serve",
            "--target",
            "scripted",
            "--firmware",
            &f.path("blink.elf").display().to_string(),
            "--listen",
            "tcp:127.0.0.1:0"
        ]
        .map(str::to_string)
        .to_vec()]
    );
    // Engine: --cosim and --events next to the result, before the case.
    let cosim = cosim_path(&handle.result);
    let events = events_path(&handle.result);
    let engine_args = lines(&f.path("engine-args.txt"));
    assert_eq!(engine_args.len(), 1);
    let args = &engine_args[0];
    let at = |flag: &str| args.iter().position(|a| a == flag).unwrap();
    assert_eq!(args[at("--cosim") + 1], cosim.display().to_string());
    assert_eq!(args[at("--events") + 1], events.display().to_string());
    assert_eq!(args.last().unwrap(), &f.case().display().to_string());
    // The cosim file has the bound port and the target, pins kept.
    let table: toml::Table = fs::read_to_string(&cosim).unwrap().parse().unwrap();
    let endpoint = &table["endpoint"][0];
    let address = endpoint["address"].as_str().unwrap();
    let port: u16 = address
        .strip_prefix("tcp:127.0.0.1:")
        .unwrap()
        .parse()
        .unwrap();
    assert_ne!(port, 0);
    assert_eq!(endpoint["target"].as_str(), Some("scripted"));
    assert_eq!(endpoint["pin"][0]["pin"].as_str(), Some("LED"));
    // Result and events: all 10 steps.
    let csv = fs::read_to_string(&handle.result).unwrap();
    assert_eq!(csv.lines().count(), 11, "{csv}");
    assert_eq!(fs::read_to_string(&events).unwrap().lines().count(), 10);
    assert_eq!(runner.events(), Some(events));
    // C3: the engine was waited for (Finished); the emu is gone.
    assert_emu_gone(&f, Duration::from_secs(3));
}

// C4, R4
#[test]
fn without_firmware_emu_not_started() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, ""), None);
    let mut runner = runner(Some(&emu));
    runner.set_firmware(Some(f.firmware(10_000)));
    runner.set_firmware(None);
    let handle = runner.start(f.request()).unwrap();
    assert_eq!(
        wait_end(&mut runner, Duration::from_secs(10)),
        RunEvent::Finished {
            result: handle.result.clone()
        }
    );
    assert!(!f.path("emu-args.txt").exists());
    assert!(!cosim_path(&handle.result).exists());
    assert_eq!(runner.events(), None);
    assert_eq!(
        fs::read_to_string(&handle.result).unwrap(),
        "time,v(a)\n0,0\n1e-06,1\n"
    );
}

// C5
#[test]
fn emu_missing_stu080_nothing_started() {
    let f = Folder::new();
    let mut runner = runner(None);
    runner.set_firmware(Some(f.firmware(10_000)));
    let error = runner.start(f.request()).unwrap_err();
    assert_eq!(error, Error::EmuNotFound);
    assert_eq!(error.code(), "STU080");
    assert_eq!(
        error.to_string(),
        "lohuwika-emu not found. Firmware simulation is not available; circuit simulation still works."
    );
    assert_eq!(runner.poll(), RunEvent::Idle);
    assert!(f.files("results").is_empty());
    assert!(!f.path("engine-args.txt").exists());
    // Through the run control with the version check: same error, no start.
    let mut control = RunControl::new(Box::new(runner)).with_check(check_with(None));
    control.set_firmware(Some(f.firmware(10_000)));
    control.run(&f.case(), &f.path("results"));
    assert_eq!(control.error(), Some(&Error::EmuNotFound));
    assert_eq!(control.state(), &RunEvent::Idle);
    assert!(f.files("results").is_empty());
}

// C6
#[test]
fn emu_protocol_99_stu081() {
    let f = Folder::new();
    let (_dir, emu) = fake(
        FAKE_EMU,
        &emu_script(&f, ""),
        Some(
            "---\n{\"name\":\"lohuwika-emu\",\"version\":\"0.9.0\",\"protocol\":{\"min\":99,\"max\":99}}\n",
        ),
    );
    let mut control =
        RunControl::new(Box::new(runner(Some(&emu)))).with_check(check_with(Some(&emu)));
    control.set_firmware(Some(f.firmware(10_000)));
    control.run(&f.case(), &f.path("results"));
    let error = control.error().unwrap();
    assert_eq!(error.code(), "STU081");
    assert_eq!(
        error.to_string(),
        "lohuwika-emu 0.9.0 uses protocol 99; this Studio needs 0.x."
    );
    assert_eq!(control.state(), &RunEvent::Idle);
    assert!(f.files("results").is_empty());
    assert!(!f.path("emu-args.txt").exists());
    assert_eq!(
        control.emu_status().map(|s| s.state),
        Some(studio_core::CompatState::Incompatible)
    );
}

// C11, R4
#[test]
fn without_firmware_emu_missing_runs() {
    let f = Folder::new();
    let mut control = RunControl::new(Box::new(runner(None))).with_check(check_with(None));
    control.run(&f.case(), &f.path("results"));
    assert_eq!(control.error(), None);
    let start = Instant::now();
    while control.poll() == &RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(matches!(control.state(), RunEvent::Finished { .. }));
    assert_eq!(control.error(), None);
    assert_eq!(control.emu_status(), None);
}

// C2 through the run control with the version check.
#[test]
fn run_control_checks_emu_then_runs() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, ""), None);
    let mut control =
        RunControl::new(Box::new(runner(Some(&emu)))).with_check(check_with(Some(&emu)));
    control.set_firmware(Some(f.firmware(10_000)));
    control.run(&f.case(), &f.path("results"));
    assert_eq!(control.error(), None);
    assert_eq!(
        control.emu_status().map(|s| s.state),
        Some(studio_core::CompatState::Compatible)
    );
    let start = Instant::now();
    while control.poll() == &RunEvent::Running {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        matches!(control.state(), RunEvent::Finished { .. }),
        "{:?}",
        control.state()
    );
    assert!(control.events().is_some_and(|e| e.is_file()));
}

#[test]
fn emu_ends_before_listening_stu082_at_once() {
    let f = Folder::new();
    let (_dir, emu) = fake(
        FAKE_EMU,
        &emu_script(
            &f,
            "stderr error EMU018: firmware 'blink.elf' is not a valid ESP32-S3 flash image\nfail 1\n",
        ),
        None,
    );
    let mut runner = runner(Some(&emu));
    runner.set_firmware(Some(f.firmware(10_000)));
    runner.start(f.request()).unwrap();
    let start = Instant::now();
    let end = wait_end(&mut runner, Duration::from_secs(4));
    assert!(start.elapsed() < Duration::from_secs(3));
    assert_eq!(
        end,
        RunEvent::Failed {
            error: Error::EmuNoListen {
                line: "error EMU018: firmware 'blink.elf' is not a valid ESP32-S3 flash image"
                    .to_string()
            }
        }
    );
    assert_eq!(
        Error::EmuNoListen {
            line: "x".to_string()
        }
        .to_string(),
        "lohuwika-emu did not start within 5 s: x"
    );
    assert!(f.files("results").is_empty());
    assert!(!f.path("engine-args.txt").exists());
}

// C8
#[test]
fn emu_exits_at_half_partial_stu083() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, "exit-at 5\n"), None);
    let mut runner = runner(Some(&emu));
    runner.set_firmware(Some(f.firmware(10_000)));
    let handle = runner.start(f.request()).unwrap();
    let start = Instant::now();
    let end = wait_end(&mut runner, Duration::from_secs(10));
    let RunEvent::Partial { result, error } = end else {
        panic!("not partial: {end:?}");
    };
    assert_eq!(result, handle.result);
    assert_eq!(error.code(), "STU083");
    assert_eq!(
        error.to_string(),
        "firmware simulation stopped: error E1023: endpoint u1 stopped: done"
    );
    // Samples up to the stop are kept.
    let csv = fs::read_to_string(&result).unwrap();
    assert_eq!(csv.lines().count(), 6, "{csv}");
    assert!(csv.ends_with("# stopped at 4e-4 s\n"), "{csv}");
    assert_eq!(runner.events(), Some(events_path(&result)));
    assert!(start.elapsed() < Duration::from_secs(3));
    assert_emu_gone(&f, Duration::from_secs(3));
}

#[test]
fn stop_while_emu_starts() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, "never-listen\n"), None);
    let mut runner = runner(Some(&emu));
    runner.set_firmware(Some(f.firmware(10_000)));
    runner.start(f.request()).unwrap();
    wait_emu_runs(&f);
    assert_eq!(runner.poll(), RunEvent::Running);
    runner.stop();
    assert_eq!(runner.poll(), RunEvent::Stopped);
    assert!(f.files("results").is_empty());
    assert!(!f.path("engine-args.txt").exists());
    assert_emu_gone(&f, Duration::from_secs(3));
}

#[test]
fn second_run_while_emu_starts_rejected() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, "never-listen\n"), None);
    let mut runner = runner(Some(&emu));
    runner.set_firmware(Some(f.firmware(10_000)));
    runner.start(f.request()).unwrap();
    assert_eq!(runner.start(f.request()), Err(Error::RunActive));
    wait_emu_runs(&f);
    drop(runner);
    // Drop kills the emu and removes the reserved result.
    assert!(f.files("results").is_empty());
    assert_emu_gone(&f, Duration::from_secs(3));
}

#[test]
fn pin_map_missing_stu087_emu_killed() {
    let f = Folder::new();
    let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, ""), None);
    let mut runner = runner(Some(&emu));
    let mut firmware = f.firmware(10_000);
    firmware.pins = Some(f.path("missing.toml"));
    runner.set_firmware(Some(firmware));
    runner.start(f.request()).unwrap();
    let end = wait_end(&mut runner, Duration::from_secs(10));
    let RunEvent::Failed { error } = end else {
        panic!("{end:?}");
    };
    assert_eq!(error.code(), "STU087");
    assert!(
        error.to_string().starts_with(&format!(
            "cannot read pin map '{}': ",
            f.path("missing.toml").display()
        )),
        "{error}"
    );
    assert!(f.files("results").is_empty());
    assert_emu_gone(&f, Duration::from_secs(3));
}

#[test]
fn cosim_file_from_pin_map() {
    let pins = "# board\n[[endpoint]]\nname = \"board\"\naddress = \"tcp:127.0.0.1:4000\"\n\n[[endpoint.pin]]\npin = \"GPIO2\"\nnet = \"gpio2\"\nmode = \"out\"\n";
    let text = cosim_toml(
        Some((Path::new("pins.toml"), pins)),
        "tcp:127.0.0.1:40123",
        "esp32s3",
    )
    .unwrap();
    let table: toml::Table = text.parse().unwrap();
    let endpoint = &table["endpoint"][0];
    assert_eq!(endpoint["name"].as_str(), Some("board"));
    assert_eq!(endpoint["address"].as_str(), Some("tcp:127.0.0.1:40123"));
    assert_eq!(endpoint["target"].as_str(), Some("esp32s3"));
    assert_eq!(endpoint["pin"][0]["net"].as_str(), Some("gpio2"));
    assert!(text.starts_with("# board\n"), "{text}");
    // Without pin map: one endpoint `u1`.
    let table: toml::Table = cosim_toml(None, "tcp:127.0.0.1:1", "scripted")
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(table["endpoint"][0]["name"].as_str(), Some("u1"));
    assert_eq!(table["endpoint"].as_array().map(Vec::len), Some(1));
}

#[test]
fn cosim_file_rejects_two_endpoints() {
    let pins = "[[endpoint]]\nname = \"a\"\n[[endpoint]]\nname = \"b\"\n";
    let error = cosim_toml(Some((Path::new("p.toml"), pins)), "tcp:127.0.0.1:1", "x").unwrap_err();
    assert_eq!(error.code(), "STU087");
    assert_eq!(
        error.to_string(),
        "cannot read pin map 'p.toml': needs exactly one [[endpoint]]"
    );
    let error = cosim_toml(Some((Path::new("p.toml"), "name = \"a\"\n")), "a", "x").unwrap_err();
    assert_eq!(
        error.to_string(),
        "cannot read pin map 'p.toml': needs exactly one [[endpoint]]"
    );
}

#[test]
fn firmware_stop_lines() {
    let stderr =
        "lohuwika: notice: x\nlohuwika: error E1022: endpoint u1: no reply within 300 ms\n";
    assert_eq!(
        firmware_stop_line(stderr).as_deref(),
        Some("error E1022: endpoint u1: no reply within 300 ms")
    );
    assert_eq!(
        firmware_stop_line("lohuwika: error E1023: endpoint u1 stopped: P0014 boom\r\n").as_deref(),
        Some("error E1023: endpoint u1 stopped: P0014 boom")
    );
    // Connection errors before the run are no firmware stop.
    assert_eq!(
        firmware_stop_line(
            "lohuwika: error E1020: endpoint u1: cannot connect to tcp:127.0.0.1:1: refused\n"
        ),
        None
    );
    assert_eq!(firmware_stop_line(""), None);
}

#[test]
fn case_firmware_setting_roundtrip() {
    let parent = tempfile::tempdir().unwrap();
    let project = Project::create(parent.path(), "board").unwrap();
    let dir = project.dir();
    assert_eq!(read_case_firmware(dir, "board.cir"), Ok(None));
    let setting = CaseFirmware {
        file: PathBuf::from("firmware/blink.elf"),
        target: "esp32s3".to_string(),
        pins: Some(PathBuf::from("cases/board.cosim.toml")),
    };
    write_case_firmware(dir, "board.cir", Some(&setting)).unwrap();
    assert_eq!(
        read_case_firmware(dir, "board.cir"),
        Ok(Some(setting.clone()))
    );
    assert_eq!(read_case_firmware(dir, "other.cir"), Ok(None));
    // Other keys stay; the project still opens.
    let text = fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
    assert!(text.contains("name = \"board\""), "{text}");
    assert!(text.contains("[firmware.\"board.cir\"]"), "{text}");
    Project::open(dir).unwrap();
    assert_eq!(
        setting.resolved(dir).file,
        dir.join("firmware").join("blink.elf")
    );
    // None removes it, and the empty table.
    write_case_firmware(dir, "board.cir", None).unwrap();
    assert_eq!(read_case_firmware(dir, "board.cir"), Ok(None));
    let after = fs::read_to_string(dir.join(PROJECT_FILE)).unwrap();
    assert!(!after.contains("firmware"), "{after}");
}

#[test]
fn case_firmware_setting_invalid_stu085() {
    let parent = tempfile::tempdir().unwrap();
    let project = Project::create(parent.path(), "board").unwrap();
    let dir = project.dir();
    let file = dir.join(PROJECT_FILE);
    let base = fs::read_to_string(&file).unwrap();
    for (entry, reason) in [
        ("target = \"esp32s3\"", "'file' is missing"),
        ("file = \"a.elf\"\ntarget = 3", "'target' is not a text"),
        ("file = \"\"\ntarget = \"x\"", "'file' is empty"),
        (
            "file = \"a.elf\"\ntarget = \"x\"\nport = 4000",
            "unknown key 'port'",
        ),
    ] {
        fs::write(
            &file,
            format!("{base}\n[firmware.\"board.cir\"]\n{entry}\n"),
        )
        .unwrap();
        let before = fs::read_to_string(&file).unwrap();
        let error = read_case_firmware(dir, "board.cir").unwrap_err();
        assert_eq!(error.code(), "STU085");
        assert_eq!(
            error.to_string(),
            format!(
                "invalid firmware setting of case 'board.cir' in studio-project.toml: {reason}"
            )
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    }
}

mod speed_medium {
    use super::*;

    #[test]
    fn stop_during_firmware_run_ends_both() {
        let f = Folder::new();
        // The emu stops answering: without Stop the run would wait 60 s.
        let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, "hang-at 1\n"), None);
        let mut runner = runner(Some(&emu));
        runner.set_firmware(Some(f.firmware(60_000)));
        let handle = runner.start(f.request()).unwrap();
        let start = Instant::now();
        while !cosim_path(&handle.result).exists() {
            assert!(start.elapsed() < Duration::from_secs(10));
            runner.poll();
            std::thread::sleep(Duration::from_millis(10));
        }
        // The emu hangs at the first step and does not see the engine go.
        std::thread::sleep(Duration::from_millis(300));
        runner.stop();
        let stopped = Instant::now();
        let end = wait_end(&mut runner, Duration::from_secs(4));
        // R3: what is left is killed after 2 s.
        assert!(stopped.elapsed() >= Duration::from_millis(1900));
        assert_eq!(end, RunEvent::Stopped);
        assert!(f.files("results").is_empty(), "{:?}", f.files("results"));
        assert_emu_gone(&f, Duration::from_secs(3));
    }

    // C7
    #[test]
    fn emu_never_listens_stu082_after_5_s() {
        let f = Folder::new();
        let (_dir, emu) = fake(
            FAKE_EMU,
            &emu_script(&f, "stderr booting QEMU\nnever-listen\n"),
            None,
        );
        let mut runner = runner(Some(&emu));
        runner.set_firmware(Some(f.firmware(10_000)));
        let start = Instant::now();
        runner.start(f.request()).unwrap();
        let end = wait_end(&mut runner, Duration::from_secs(10));
        let took = start.elapsed();
        assert!(
            took >= EMU_START_TIMEOUT - Duration::from_millis(500)
                && took <= EMU_START_TIMEOUT + Duration::from_millis(500),
            "{took:?}"
        );
        assert_eq!(
            end,
            RunEvent::Failed {
                error: Error::EmuNoListen {
                    line: "booting QEMU".to_string()
                }
            }
        );
        assert_eq!(
            end_text(&end),
            "STU082: lohuwika-emu did not start within 5 s: booting QEMU"
        );
        assert!(f.files("results").is_empty());
        assert!(!f.path("engine-args.txt").exists());
        assert_emu_gone(&f, Duration::from_secs(3));
    }

    fn end_text(event: &RunEvent) -> String {
        match event {
            RunEvent::Failed { error } => format!("{}: {error}", error.code()),
            other => format!("{other:?}"),
        }
    }

    // Emu hangs: the engine reply timeout (E1022), emu killed after 2 s.
    #[test]
    fn emu_hangs_partial_e1022_and_killed() {
        let f = Folder::new();
        let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, "hang-at 5\n"), None);
        let mut runner = runner(Some(&emu));
        runner.set_firmware(Some(f.firmware(300)));
        runner.start(f.request()).unwrap();
        let end = wait_end(&mut runner, Duration::from_secs(10));
        let RunEvent::Partial { error, result } = end else {
            panic!("{end:?}");
        };
        assert_eq!(
            error.to_string(),
            "firmware simulation stopped: error E1022: endpoint u1: no reply within 300 ms"
        );
        assert!(result.is_file());
        assert_emu_gone(&f, Duration::from_secs(1));
    }

    // R3: an emu that stays after `bye` is killed after 2 s.
    #[test]
    fn emu_left_after_bye_killed_after_2_s() {
        let f = Folder::new();
        let (_dir, emu) = fake(FAKE_EMU, &emu_script(&f, "linger\n"), None);
        let mut runner = runner(Some(&emu));
        runner.set_firmware(Some(f.firmware(10_000)));
        runner.start(f.request()).unwrap();
        let start = Instant::now();
        let end = wait_end(&mut runner, Duration::from_secs(10));
        assert!(matches!(end, RunEvent::Finished { .. }), "{end:?}");
        assert!(start.elapsed() >= Duration::from_secs(2));
        assert_emu_gone(&f, Duration::from_secs(1));
        assert_eq!(results(&f.path("results")).len(), 1);
    }
}

/// C9: the ESP32-S3 demo board (LoHuWiKa `examples/esp32-demo`, emu#020)
/// with the real programs. Studio's run must equal the CLI run of the
/// example README byte for byte (result CSV and events). Needs
/// `LOHUWIKA_BIN`, `LOHUWIKA_EMU_BIN` (finds its emulators: package layout),
/// `LOHUWIKA_REPO` (LoHuWiKa checkout) and `LOHUWIKA_EMU_FIRMWARE`
/// (`demo.bin`). Fails without them.
mod speed_medium_real {
    use super::*;
    use std::io::{BufRead as _, BufReader};
    use std::process::{Command, Stdio};

    fn var(name: &str) -> PathBuf {
        PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("setup: {name} not set")))
    }

    /// The CLI run of the README: emu by hand, then `lohuwika run --cosim`.
    fn cli_run(engine: &Path, emu: &Path, firmware: &Path, demo: &Path, out: &Path) {
        let mut child = Command::new(emu)
            .args(serve_args("esp32s3", firmware))
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let address = line.trim().strip_prefix("listening on ").unwrap();
        let cosim = fs::read_to_string(demo.join("cosim.toml"))
            .unwrap()
            .replace("tcp:127.0.0.1:4000", address);
        fs::write(out.join("cosim.toml"), cosim).unwrap();
        let status = Command::new(engine)
            .arg("run")
            .arg(demo.join("circuit.cir"))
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
        while child.try_wait().unwrap().is_none() {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "CLI emu still running"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    #[ignore = "needs LOHUWIKA_BIN, LOHUWIKA_EMU_BIN, LOHUWIKA_REPO, LOHUWIKA_EMU_FIRMWARE"]
    fn needs_real_esp32_demo() {
        let engine = var("LOHUWIKA_BIN");
        let emu = var("LOHUWIKA_EMU_BIN");
        let demo = var("LOHUWIKA_REPO").join("examples").join("esp32-demo");
        let firmware = var("LOHUWIKA_EMU_FIRMWARE");
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let cases = dir.path().join("cases");
        let results_dir = dir.path().join("results");
        fs::create_dir(&cases).unwrap();
        fs::create_dir(&results_dir).unwrap();
        fs::copy(demo.join("circuit.cir"), cases.join("circuit.cir")).unwrap();
        let mut runner = CliRunner::with_lookup(Some(engine.clone()), None, None)
            .with_emu(Some(emu.clone().into_os_string()));
        runner.set_firmware(Some(CaseFirmware {
            file: firmware.clone(),
            target: "esp32s3".to_string(),
            pins: Some(demo.join("cosim.toml")),
        }));
        let mut control = RunControl::new(Box::new(runner)).with_check(CompatCheck::new(
            Compat::CURRENT,
            Arc::new(CliProber::with_lookup(
                Some(engine.clone()),
                None,
                Some(emu.clone().into_os_string()),
                None,
            )),
        ));
        control.set_firmware(Some(CaseFirmware {
            file: firmware.clone(),
            target: "esp32s3".to_string(),
            pins: Some(demo.join("cosim.toml")),
        }));
        control.run(&cases.join("circuit.cir"), &results_dir);
        assert_eq!(control.error(), None);
        let start = Instant::now();
        while control.poll() == &RunEvent::Running {
            assert!(
                start.elapsed() < Duration::from_secs(120),
                "run did not end"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        let RunEvent::Finished { result } = control.state().clone() else {
            panic!("{:?}\n{}", control.state(), control.stderr());
        };
        let events = control.events().unwrap();
        cli_run(&engine, &emu, &firmware, &demo, dir.path());
        assert!(
            fs::read(&result).unwrap() == fs::read(dir.path().join("cli.csv")).unwrap(),
            "result differs from the CLI run"
        );
        assert!(
            fs::read(&events).unwrap() == fs::read(dir.path().join("events.jsonl")).unwrap(),
            "events differ from the CLI run"
        );
        assert!(fs::metadata(&events).unwrap().len() > 0);
    }
}
