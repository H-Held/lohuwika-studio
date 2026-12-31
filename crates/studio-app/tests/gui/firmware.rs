// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Firmware setting of a case in the window (studio#009 R1, R4, eval C1,
//! C10): target list from `fake-emu list-targets`, saved setting, run with
//! firmware, partial result line.

use lohuwika_studio::{
    CHECK_AGAIN, FIRMWARE_CHECKBOX, FIRMWARE_FILE_LABEL, FIRMWARE_HEADING, PINS_LABEL,
    RELOAD_TARGETS, SAVE_FIRMWARE,
};
use studio_core::{
    CaseFirmware, Compat, CompatCheck, CompatState, EmuInfo, EngineInfo, PROJECT_FILE, Probe,
    Prober, ProtocolRange, Version, read_case_firmware,
};

use super::*;

/// `fake-emu`: test bin of studio-core, found as `fake-libcheck` in
/// `tests/library.rs` (a bin of another package has no `CARGO_BIN_EXE_*`;
/// `cargo test --workspace` builds it): folders above the test binary, then
/// `CARGO_TARGET_DIR` and the workspace `target/`.
fn fake_emu() -> PathBuf {
    fake_program("fake-emu")
}

/// Test program `name` of studio-core.
pub fn fake_program(name: &str) -> PathBuf {
    let name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let exe = std::env::current_exe().unwrap_or_default();
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let targets = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .into_iter()
        .chain([workspace])
        .map(|dir| dir.join(profile));
    let candidates: Vec<PathBuf> = exe
        .ancestors()
        .skip(1)
        .map(Path::to_path_buf)
        .chain(targets)
        .map(|dir| dir.join(&name))
        .collect();
    let found = candidates.iter().find(|file| file.is_file());
    assert!(
        found.is_some(),
        "setup: {name} not found in {candidates:?}; run `cargo test --workspace`"
    );
    found.cloned().unwrap_or_default()
}

/// Both programs compatible, in process.
struct OkProber;

impl Prober for OkProber {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        Probe::Found(EngineInfo {
            version: "0.1.0".to_string(),
            api: Version { major: 0, minor: 1 },
        })
    }

    fn probe_emu(&self) -> Probe<EmuInfo> {
        Probe::Found(EmuInfo {
            version: "0.0.0".to_string(),
            protocol: ProtocolRange { min: 0, max: 0 },
        })
    }
}

/// What the app gave the runner.
#[derive(Default)]
struct Seen {
    firmware: Vec<Option<CaseFirmware>>,
    starts: usize,
    end: Option<RunEvent>,
}

struct FirmwareRunner {
    seen: Arc<Mutex<Seen>>,
    last: RunEvent,
}

impl Runner for FirmwareRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        self.seen.lock().unwrap().starts += 1;
        self.last = RunEvent::Running;
        Ok(RunHandle {
            result: request.results_dir.join("board.csv"),
            case: request.case,
        })
    }

    fn stop(&mut self) {}

    fn poll(&mut self) -> RunEvent {
        if let Some(end) = self.seen.lock().unwrap().end.take() {
            self.last = end;
        }
        self.last.clone()
    }

    fn set_firmware(&mut self, firmware: Option<CaseFirmware>) {
        self.seen.lock().unwrap().firmware.push(firmware);
    }
}

/// Fake emu in its own folder with `fake-emu.txt` = `script`.
fn emu(script: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let fake = fake_emu();
    let program = dir.path().join(fake.file_name().unwrap());
    fs::hard_link(&fake, &program).unwrap();
    fs::write(dir.path().join("fake-emu.txt"), script).unwrap();
    (dir, program)
}

/// Project "Board" with case `board.cir` selected.
fn firmware_harness(
    emu: Option<PathBuf>,
) -> (tempfile::TempDir, Harness<'static, App>, Arc<Mutex<Seen>>) {
    firmware_harness_with(emu, Arc::new(OkProber))
}

/// As [`firmware_harness`] with the version check of `prober`.
fn firmware_harness_with(
    emu: Option<PathBuf>,
    prober: Arc<dyn Prober>,
) -> (tempfile::TempDir, Harness<'static, App>, Arc<Mutex<Seen>>) {
    let parent = tempfile::tempdir().unwrap();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(FirmwareRunner {
            seen: seen.clone(),
            last: RunEvent::Idle,
        }),
    )
    .with_compat_check(CompatCheck::new(Compat::CURRENT, prober))
    .with_emu_program(emu);
    // Tall window: the firmware fields and Save fit below Run.
    let mut harness = Harness::builder()
        .with_size(eframe::egui::vec2(1400.0, 1400.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    new_project(&mut harness, "Board");
    let cases = parent.path().join("Board").join("cases");
    fs::write(cases.join("board.cir"), "* board\n").unwrap();
    harness.run();
    harness.get_by_label("board.cir").click();
    harness.run();
    (parent, harness, seen)
}

/// Turns firmware on and waits until the target list is read.
fn enable(harness: &mut Harness<'_, App>) {
    harness.get_by_label(FIRMWARE_HEADING).click();
    harness.run();
    harness
        .get_by_role_and_label(Role::CheckBox, FIRMWARE_CHECKBOX)
        .click();
    // The target list starts loading: no settled run.
    harness.step();
    wait_targets(harness);
}

fn wait_targets(harness: &mut Harness<'_, App>) {
    let start = std::time::Instant::now();
    while harness.state().firmware().targets().is_loading() {
        assert!(start.elapsed() < std::time::Duration::from_secs(10));
        std::thread::sleep(std::time::Duration::from_millis(10));
        // The panel repaints every 50 ms while loading: step, do not settle.
        harness.step();
    }
    harness.run();
}

fn radio_labels(harness: &Harness<'_, App>) -> Vec<String> {
    harness
        .query_all_by(|node| node.role() == Role::RadioButton)
        .map(|node| node.accesskit_node().label().unwrap_or_default())
        .collect()
}

fn type_into(harness: &mut Harness<'_, App>, label: &str, text: &str) {
    let field = harness.get_by_role_and_label(Role::TextInput, label);
    field.focus();
    field.type_text(text);
    harness.run();
}

// C1
#[test]
fn target_list_shows_exactly_the_emu_targets() {
    let (_emu_dir, program) = emu("");
    let (parent, mut harness, seen) = firmware_harness(Some(program));
    assert!(radio_labels(&harness).is_empty());
    enable(&mut harness);
    assert_eq!(
        radio_labels(&harness),
        [
            "scripted (Scripted microcontroller, available)",
            "esp32s3 (ESP32-S3, not built)",
            "atmega328p (Fake target, available)"
        ]
    );
    // Choose, fill in, save: the setting is in the project file.
    harness
        .get_by_role_and_label(Role::RadioButton, "esp32s3 (ESP32-S3, not built)")
        .click();
    harness.run();
    type_into(&mut harness, FIRMWARE_FILE_LABEL, "firmware/demo.bin");
    type_into(&mut harness, PINS_LABEL, "cases/board.cosim.toml");
    click(&mut harness, SAVE_FIRMWARE);
    let dir = parent.path().join("Board");
    let setting = CaseFirmware {
        file: PathBuf::from("firmware/demo.bin"),
        target: "esp32s3".to_string(),
        pins: Some(PathBuf::from("cases/board.cosim.toml")),
    };
    assert_eq!(
        read_case_firmware(&dir, "board.cir"),
        Ok(Some(setting.clone()))
    );
    // Run gives the runner the setting with paths in the project.
    click(&mut harness, "Run");
    let seen = seen.lock().unwrap();
    assert_eq!(seen.starts, 1);
    assert_eq!(seen.firmware.last(), Some(&Some(setting.resolved(&dir))));
}

// C10
#[test]
fn target_list_error_stu084_and_empty() {
    let (_emu_dir, program) = emu("targets-fail error EMU006: no targets here\n");
    let (_parent, mut harness, _seen) = firmware_harness(Some(program));
    enable(&mut harness);
    assert!(radio_labels(&harness).is_empty());
    harness.get_by_label("error STU084: cannot read targets: error EMU006: no targets here");
    // Reload reads again: same answer.
    click(&mut harness, RELOAD_TARGETS);
    wait_targets(&mut harness);
    assert!(radio_labels(&harness).is_empty());
    harness.get_by_label("error STU084: cannot read targets: error EMU006: no targets here");
}

#[test]
fn no_emu_program_stu080_in_target_list() {
    let (_parent, mut harness, _seen) = firmware_harness(None);
    enable(&mut harness);
    assert!(radio_labels(&harness).is_empty());
    harness.get_by_label(
        "error STU080: lohuwika-emu not found. Firmware simulation is not available; circuit simulation still works.",
    );
}

// R4, C4: firmware off, the runner gets none.
#[test]
fn run_without_firmware_setting() {
    let (_emu_dir, program) = emu("");
    let (parent, mut harness, seen) = firmware_harness(Some(program));
    click(&mut harness, "Run");
    let text = fs::read_to_string(parent.path().join("Board").join(PROJECT_FILE)).unwrap();
    assert!(!text.contains("firmware"), "{text}");
    let seen = seen.lock().unwrap();
    assert_eq!(seen.starts, 1);
    assert_eq!(seen.firmware, [None]);
}

#[test]
fn run_with_incomplete_setting_stu085_no_start() {
    let (_emu_dir, program) = emu("");
    let (parent, mut harness, seen) = firmware_harness(Some(program));
    enable(&mut harness);
    click(&mut harness, "Run");
    harness.get_by_label(
        "error STU085: invalid firmware setting of case 'board.cir' in studio-project.toml: choose a firmware file and a target",
    );
    assert_eq!(seen.lock().unwrap().starts, 0);
    let text = fs::read_to_string(parent.path().join("Board").join(PROJECT_FILE)).unwrap();
    assert!(!text.contains("firmware"), "{text}");
}

#[test]
fn partial_run_state_line() {
    let (_emu_dir, program) = emu("");
    let (parent, mut harness, seen) = firmware_harness(Some(program));
    click(&mut harness, "Run");
    let result = parent
        .path()
        .join("Board")
        .join("results")
        .join("board.csv");
    fs::write(&result, "time,v(a)\n0,1\n# stopped at 0 s\n").unwrap();
    seen.lock().unwrap().end = Some(RunEvent::Partial {
        result,
        error: Error::FirmwareStopped {
            line: "error E1023: endpoint u1 stopped: done".to_string(),
        },
    });
    harness.run();
    harness.get_by_label(
        "Partial: board.csv (error STU083: firmware simulation stopped: error E1023: endpoint u1 stopped: done)",
    );
}

/// The section is closed for a case without firmware (no extra checkbox in
/// the run panel) and open for a case with a saved setting.
#[test]
fn section_closed_without_firmware_open_with_it() {
    let (_emu_dir, program) = emu("");
    let (parent, mut harness, _seen) = firmware_harness(Some(program));
    assert!(
        harness
            .query_by_role_and_label(Role::CheckBox, FIRMWARE_CHECKBOX)
            .is_none()
    );
    let dir = parent.path().join("Board");
    fs::write(dir.join("cases").join("led.cir"), "* led\n").unwrap();
    studio_core::write_case_firmware(
        &dir,
        "led.cir",
        Some(&CaseFirmware {
            file: PathBuf::from("blink.elf"),
            target: "scripted".to_string(),
            pins: None,
        }),
    )
    .unwrap();
    harness.run();
    harness.get_by_label("led.cir").click();
    // The section opens and the target list starts loading: no settled run.
    harness.step();
    wait_targets(&mut harness);
    harness.get_by_role_and_label(Role::CheckBox, FIRMWARE_CHECKBOX);
    assert_eq!(
        radio_labels(&harness)[0],
        "scripted (Scripted microcontroller, available)"
    );
}

/// lohuwika-emu that is missing until the flag is set.
struct InstalledLater(Arc<Mutex<bool>>);

impl Prober for InstalledLater {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        OkProber.probe_engine()
    }

    fn probe_emu(&self) -> Probe<EmuInfo> {
        if *self.0.lock().unwrap() {
            OkProber.probe_emu()
        } else {
            Probe::NotFound
        }
    }
}

/// A run without firmware checks no lohuwika-emu: the state of "Check again"
/// stays, not the one of an older firmware run (studio#064).
#[test]
fn run_without_firmware_keeps_the_emu_state() {
    let (_emu_dir, program) = emu("");
    let there = Arc::new(Mutex::new(false));
    let prober = InstalledLater(there.clone());
    let (parent, mut harness, seen) = firmware_harness_with(Some(program), Arc::new(prober));
    enable(&mut harness);
    type_into(&mut harness, FIRMWARE_FILE_LABEL, "blink.elf");
    harness.get_by_label_contains("scripted (").click();
    harness.run();
    click(&mut harness, "Run");
    assert_eq!(seen.lock().unwrap().starts, 0);
    assert_eq!(harness.state().emu_status().state, CompatState::NotFound);
    *there.lock().unwrap() = true;
    click(&mut harness, CHECK_AGAIN);
    assert_eq!(harness.state().emu_status().state, CompatState::Compatible);
    harness
        .get_by_role_and_label(Role::CheckBox, FIRMWARE_CHECKBOX)
        .click();
    harness.run();
    click(&mut harness, "Run");
    assert_eq!(seen.lock().unwrap().starts, 1);
    assert_eq!(seen.lock().unwrap().firmware.last(), Some(&None));
    assert_eq!(harness.state().emu_status().state, CompatState::Compatible);
    drop(parent);
}

/// The other way round: a run with firmware shows the state of its own check
/// (studio#064).
#[test]
fn run_with_firmware_shows_its_own_emu_state() {
    let (_emu_dir, program) = emu("");
    let there = Arc::new(Mutex::new(false));
    let prober = InstalledLater(there.clone());
    let (_parent, mut harness, seen) = firmware_harness_with(Some(program), Arc::new(prober));
    enable(&mut harness);
    type_into(&mut harness, FIRMWARE_FILE_LABEL, "blink.elf");
    harness.get_by_label_contains("scripted (").click();
    harness.run();
    assert_eq!(harness.state().emu_status().state, CompatState::NotFound);
    *there.lock().unwrap() = true;
    click(&mut harness, "Run");
    assert_eq!(seen.lock().unwrap().starts, 1);
    assert_eq!(harness.state().emu_status().state, CompatState::Compatible);
    seen.lock().unwrap().end = Some(RunEvent::Stopped);
    harness.run();
    *there.lock().unwrap() = false;
    click(&mut harness, "Run");
    assert_eq!(seen.lock().unwrap().starts, 1);
    assert_eq!(harness.state().emu_status().state, CompatState::NotFound);
}
