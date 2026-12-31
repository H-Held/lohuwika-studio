// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! Version probes as own process (studio#007, eval C3 to C6, C10, C13, C17).
//! Helpers `fake-engine` and `fake-emu`, linked per test next to a script
//! `fake-version.txt` (see `src/fake_version.rs`). C13 needs the real
//! programs: `LOHUWIKA_BIN` and `LOHUWIKA_EMU_BIN`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use studio_core::{
    CliProber, CliRunner, Compat, CompatCheck, CompatState, EmuInfo, Ended, EngineInfo, Probe,
    Prober, ProtocolRange, RunControl, RunEvent, Status, Version, probe_emu, probe_engine,
};
use tempfile::TempDir;

const FAKE_ENGINE: &str = env!("CARGO_BIN_EXE_fake-engine");
const FAKE_EMU: &str = env!("CARGO_BIN_EXE_fake-emu");

/// Copy of `fake` in a new folder, with `script` as `fake-version.txt`.
fn fake(fake: &str, script: Option<&str>) -> (TempDir, PathBuf) {
    // Hard link, not copy: a copy is open for writing a moment, and a
    // process forked then by another test makes its start fail (ETXTBSY).
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let name = Path::new(fake).file_name().unwrap();
    let program = dir.path().join(name);
    fs::hard_link(fake, &program).unwrap();
    if let Some(script) = script {
        set_script(&program, script);
    }
    (dir, program)
}

fn set_script(program: &Path, script: &str) {
    fs::write(program.with_file_name("fake-version.txt"), script).unwrap();
}

fn engine_status(program: &Path) -> Status {
    Compat::CURRENT.engine_status(probe_engine(program))
}

fn message(status: &Status) -> String {
    status.message().unwrap_or_default()
}

#[test]
fn reads_versions_default_lines() {
    let (_dir, engine) = fake(FAKE_ENGINE, None);
    assert_eq!(
        probe_engine(&engine),
        Probe::Found(EngineInfo {
            version: "0.1.0".to_string(),
            api: Version { major: 0, minor: 1 },
        })
    );
    let (_dir, emu) = fake(FAKE_EMU, None);
    assert_eq!(
        probe_emu(&emu),
        Probe::Found(EmuInfo {
            version: "0.0.0".to_string(),
            protocol: ProtocolRange { min: 0, max: 0 },
        })
    );
}

#[test]
fn reads_versions_as_printed_extra_fields_ignored() {
    let (_dir, engine) = fake(
        FAKE_ENGINE,
        Some(
            "---\n{\"future\":[1,2],\"api\":\"0.1\",\"name\":\"lohuwika\",\"version\":\"0.7.3-dev\",\"protocol\":4}\nsecond line\n",
        ),
    );
    assert_eq!(
        probe_engine(&engine),
        Probe::Found(EngineInfo {
            version: "0.7.3-dev".to_string(),
            api: Version { major: 0, minor: 1 },
        })
    );
    let (_dir, emu) = fake(
        FAKE_EMU,
        Some(
            "---\n{\"name\":\"lohuwika-emu\",\"version\":\"1.2.3\",\"protocol\":{\"min\":2,\"max\":5,\"x\":0},\"extra\":true}\n",
        ),
    );
    assert_eq!(
        probe_emu(&emu),
        Probe::Found(EmuInfo {
            version: "1.2.3".to_string(),
            protocol: ProtocolRange { min: 2, max: 5 },
        })
    );
}

#[test]
fn reads_versions_through_cli_prober() {
    let (_dir, engine) = fake(FAKE_ENGINE, None);
    let (_dir2, emu) = fake(FAKE_EMU, None);
    let prober = CliProber::with_lookup(None, Some(engine.into()), Some(emu.into()), None);
    let (engine, emu) = CompatCheck::new(Compat::CURRENT, Arc::new(prober)).both();
    assert_eq!(engine.state, CompatState::Compatible);
    assert_eq!(emu.state, CompatState::Compatible);
}

#[test]
fn reads_versions_not_found_without_programs() {
    let empty = tempfile::tempdir().unwrap();
    let prober = CliProber::with_lookup(None, None, None, Some(empty.path().into()));
    assert_eq!(prober.probe_engine(), Probe::NotFound);
    assert_eq!(prober.probe_emu(), Probe::NotFound);
    let missing = empty.path().join("lohuwika");
    let prober = CliProber::with_lookup(Some(missing), None, None, None);
    assert_eq!(prober.probe_engine(), Probe::NotFound);
}

/// Lines in `file` now.
fn ticks(file: &Path) -> usize {
    fs::read_to_string(file).unwrap_or_default().lines().count()
}

#[test]
fn unknown_output_hello() {
    let (_dir, engine) = fake(FAKE_ENGINE, Some("---\nhello\n"));
    let status = engine_status(&engine);
    assert_eq!(status.state, CompatState::Unknown);
    assert!(status.blocks());
    assert_eq!(
        message(&status),
        "LoHuWiKa engine gave no readable version: the output is not a JSON object, exit code 0. \
         First output line: \"hello\". (STU063)"
    );
}

#[test]
fn unknown_output_missing_api_field() {
    let line = r#"{"name":"lohuwika","version":"0.1.0","protocol":0}"#;
    let (_dir, engine) = fake(FAKE_ENGINE, Some(&format!("---\n{line}\n")));
    let status = engine_status(&engine);
    assert_eq!(status.state, CompatState::Unknown);
    assert_eq!(
        message(&status),
        format!(
            "LoHuWiKa engine gave no readable version: field 'api' is missing, exit code 0. \
             First output line: \"{line}\". (STU063)"
        )
    );
    assert_eq!(status.found, None);
}

#[test]
fn unknown_output_exit_code_and_stderr_line() {
    let (_dir, engine) = fake(FAKE_ENGINE, Some("stderr boom: no licence\nexit 2\n"));
    let status = engine_status(&engine);
    assert_eq!(status.state, CompatState::Unknown);
    assert_eq!(
        message(&status),
        "LoHuWiKa engine gave no readable version: the program ended with an error, exit code 2. \
         First output line: \"boom: no licence\". (STU063)"
    );
}

#[test]
fn unknown_output_sign_spaces_leading_zeros() {
    for api in ["+0.1", " 0.1", "0.1 ", "00.1", "0.01", "0", "-1.0"] {
        let line = format!(r#"{{"api":"{api}","version":"0.1.0"}}"#);
        let (_dir, engine) = fake(FAKE_ENGINE, Some(&format!("---\n{line}\n")));
        let status = engine_status(&engine);
        assert_eq!(status.state, CompatState::Unknown, "{api}");
        assert_eq!(
            message(&status),
            format!(
                "LoHuWiKa engine gave no readable version: field 'api': invalid version '{api}', \
                 expected MAJOR.MINOR (STU001), exit code 0. First output line: \"{line}\". (STU063)"
            )
        );
    }
}

#[test]
fn unknown_output_emu() {
    let cases = [
        (
            r#"{"version":"0.0.0","protocol":{"min":-1,"max":0}}"#,
            "field 'protocol.min' is not a whole number",
        ),
        (
            r#"{"version":"0.0.0","protocol":{"min":3,"max":1}}"#,
            "field 'protocol': min 3 is greater than max 1",
        ),
        (
            r#"{"version":"0.0.0","protocol":0}"#,
            "field 'protocol' is not an object",
        ),
        (
            r#"{"protocol":{"min":0,"max":0}}"#,
            "field 'version' is missing",
        ),
    ];
    for (line, reason) in cases {
        let (_dir, emu) = fake(FAKE_EMU, Some(&format!("---\n{line}\n")));
        let status = Compat::CURRENT.emu_status(probe_emu(&emu));
        assert_eq!(status.state, CompatState::Unknown, "{line}");
        assert_eq!(
            message(&status),
            format!(
                "lohuwika-emu gave no readable version: {reason}, exit code 0. First output line: \
                 \"{line}\". (STU063)"
            )
        );
    }
}

/// Prober that counts engine probes and asks a real one.
struct Counting {
    inner: CliProber,
    engine_probes: AtomicUsize,
}

impl Prober for Counting {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        self.engine_probes.fetch_add(1, Ordering::SeqCst);
        self.inner.probe_engine()
    }
    fn probe_emu(&self) -> Probe<EmuInfo> {
        self.inner.probe_emu()
    }
}

/// Project folder with a case `<command>` and an empty `results`.
fn project(command: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("a.cir");
    fs::write(&case, format!("{command}\n")).unwrap();
    let results = dir.path().join("results");
    fs::create_dir(&results).unwrap();
    (dir, case, results)
}

fn wait_end(run: &mut RunControl) -> RunEvent {
    let deadline = Instant::now() + Duration::from_secs(10);
    while run.poll() == &RunEvent::Running {
        assert!(Instant::now() < deadline, "run did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
    run.state().clone()
}

fn run_control(engine: &Path) -> (RunControl, Arc<Counting>) {
    let prober = Arc::new(Counting {
        inner: CliProber::with_lookup(Some(engine.to_path_buf()), None, None, None),
        engine_probes: AtomicUsize::new(0),
    });
    let check = CompatCheck::new(Compat::CURRENT, Arc::clone(&prober) as Arc<dyn Prober>);
    let runner = CliRunner::with_lookup(Some(engine.to_path_buf()), None, None);
    (RunControl::new(Box::new(runner)).with_check(check), prober)
}

#[test]
fn checks_before_run() {
    let (_dir, engine) = fake(FAKE_ENGINE, None);
    let (_project, case, results) = project("ok");
    let (mut run, prober) = run_control(&engine);
    run.run(&case, &results);
    assert!(matches!(wait_end(&mut run), RunEvent::Finished { .. }));
    run.run(&case, &results);
    assert!(matches!(wait_end(&mut run), RunEvent::Finished { .. }));
    assert_eq!(prober.engine_probes.load(Ordering::SeqCst), 2);
    // The third run sees the engine changed in between.
    set_script(&engine, "---\n{\"api\":\"0.2\",\"version\":\"0.2.0\"}\n");
    run.run(&case, &results);
    assert_eq!(prober.engine_probes.load(Ordering::SeqCst), 3);
    assert_eq!(
        run.engine_status().unwrap().state,
        CompatState::Incompatible
    );
    assert_eq!(run.error().unwrap().code(), "STU060");
}

#[test]
fn no_run_when_incompatible() {
    let (_dir, engine) = fake(
        FAKE_ENGINE,
        Some("---\n{\"api\":\"0.2\",\"version\":\"0.2.0\"}\n"),
    );
    let (_project, case, results) = project("ok");
    let (mut run, _prober) = run_control(&engine);
    run.run(&case, &results);
    let error = run.error().unwrap();
    assert_eq!(
        format!("{error} ({})", error.code()),
        "LoHuWiKa engine 0.2 is not compatible with this LoHuWiKa Studio. Studio supports engine \
         API 0.1. Please install a matching LoHuWiKa or update LoHuWiKa Studio. (STU060)"
    );
    // No process started: no result reserved, state unchanged.
    assert_eq!(run.poll(), &RunEvent::Idle);
    assert_eq!(fs::read_dir(&results).unwrap().count(), 0);
}

#[test]
fn no_run_when_unknown() {
    let (_dir, engine) = fake(FAKE_ENGINE, Some("---\nhello\n"));
    let (_project, case, results) = project("ok");
    let (mut run, _prober) = run_control(&engine);
    run.run(&case, &results);
    assert_eq!(run.error().unwrap().code(), "STU063");
    assert_eq!(run.poll(), &RunEvent::Idle);
    assert_eq!(fs::read_dir(&results).unwrap().count(), 0);
}

/// Runs `probe` on its own thread; fails after `limit`.
fn within<T: Send + 'static>(limit: Duration, probe: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(probe());
    });
    receiver
        .recv_timeout(limit)
        .expect("probe did not end within the limit")
}

mod speed_medium {
    use super::*;

    #[test]
    fn timeout_after_5_s_and_killed() {
        let (dir, engine) = fake(FAKE_ENGINE, None);
        let tick = dir.path().join("tick.txt");
        set_script(&engine, &format!("tick {}\nsleep 30000\n", tick.display()));
        let start = Instant::now();
        let probe = within(Duration::from_secs(15), move || probe_engine(&engine));
        let took = start.elapsed();
        assert!(took >= Duration::from_secs(5), "{took:?}");
        assert!(took < Duration::from_secs(7), "{took:?}");
        let Probe::Unknown(unknown) = &probe else {
            panic!("expected Unknown, got {probe:?}");
        };
        assert_eq!(unknown.ended, Ended::TimedOut);
        let status = Compat::CURRENT.engine_status(probe);
        assert_eq!(status.state, CompatState::Unknown);
        assert!(message(&status).contains("timed out after 5 s"));
        assert!(message(&status).starts_with("LoHuWiKa engine "));
        // Killed: the file stops growing.
        std::thread::sleep(Duration::from_millis(200));
        let before = ticks(&tick);
        assert!(before > 0, "the fake never ran");
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(ticks(&tick), before, "process still running");
    }

    #[test]
    fn slow_but_valid_after_3_s() {
        let (_dir, engine) = fake(
            FAKE_ENGINE,
            Some("sleep 3000\n---\n{\"api\":\"0.1\",\"version\":\"0.1.0\"}\n"),
        );
        let start = Instant::now();
        let status = within(Duration::from_secs(15), move || engine_status(&engine));
        assert!(start.elapsed() >= Duration::from_secs(3));
        assert_eq!(status.state, CompatState::Compatible);
        assert_eq!(status.message(), None);
    }
}

/// Fields of `program --version --json`, read here without Studio code.
fn own_output(program: &Path) -> serde_json::Value {
    let output = std::process::Command::new(program)
        .args(["--version", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
#[ignore = "needs the real lohuwika and lohuwika-emu: LOHUWIKA_BIN, LOHUWIKA_EMU_BIN"]
fn needs_real_programs() {
    let engine = PathBuf::from(std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN not set"));
    let emu =
        PathBuf::from(std::env::var_os("LOHUWIKA_EMU_BIN").expect("LOHUWIKA_EMU_BIN not set"));
    let prober = CliProber::with_lookup(
        None,
        Some(engine.clone().into()),
        Some(emu.clone().into()),
        None,
    );
    let (engine_status, emu_status) = CompatCheck::new(Compat::CURRENT, Arc::new(prober)).both();
    assert_eq!(
        engine_status.state,
        CompatState::Compatible,
        "{engine_status:?}"
    );
    assert_eq!(emu_status.state, CompatState::Compatible, "{emu_status:?}");
    let own = own_output(&engine);
    assert_eq!(
        engine_status.found.unwrap(),
        format!(
            "{} (API {})",
            own["version"].as_str().unwrap(),
            own["api"].as_str().unwrap()
        )
    );
    let own = own_output(&emu);
    let (min, max) = (&own["protocol"]["min"], &own["protocol"]["max"]);
    let range = if min == max {
        min.to_string()
    } else {
        format!("{min}..{max}")
    };
    assert_eq!(
        emu_status.found.unwrap(),
        format!("{} (protocol {range})", own["version"].as_str().unwrap())
    );
}

/// C9: the ESP32-S3 demo board (LoHuWiKa `examples/esp32-demo`, emu#020)
/// with the real programs. Studio's run must equal the CLI run of the
/// example README byte for byte (result CSV and events). Needs
/// `LOHUWIKA_BIN`, `LOHUWIKA_EMU_BIN` (finds its emulators: package layout),
/// `LOHUWIKA_REPO` (LoHuWiKa checkout) and `LOHUWIKA_EMU_FIRMWARE`
/// (`demo.bin`). Fails without them. Named `needs_real_programs_*`: the CI
/// engine job (studio#032) has no lohuwika-emu and skips these.
mod firmware_demo {
    mod speed_medium {
        use std::fs;
        use std::path::{Path, PathBuf};
        use std::sync::Arc;
        use std::time::{Duration, Instant};

        use std::io::{BufRead as _, BufReader};
        use std::process::{Command, Stdio};
        use studio_core::{
            CaseFirmware, CliProber, CliRunner, Compat, CompatCheck, RunControl, RunEvent, Runner,
            serve_args,
        };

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
        fn needs_real_programs_esp32_demo() {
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
}
