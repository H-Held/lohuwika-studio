// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

/// Waveform viewer tests (studio#008).
#[path = "gui/waveform.rs"]
mod waveform;

/// CPU core slider tests (studio#006).
#[path = "gui/threads.rs"]
mod threads;

/// Progress panel (studio#005).
#[path = "gui/progress.rs"]
mod progress;

/// Version check dialog and badge (studio#007).
#[path = "gui/compat.rs"]
mod compat;

/// Firmware setting of a case (studio#009).
#[path = "gui/firmware.rs"]
mod firmware;

/// Pane modes and `NO_SIGNAL` of the waveform panel (studio#039).
#[path = "gui/panes.rs"]
mod panes;

/// Pins and UART of a firmware run (studio#010).
#[path = "gui/pins.rs"]
mod pins;

/// Examples menu and product acceptance (studio#011).
#[path = "gui/examples.rs"]
mod examples;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{App, ENGINE_LABEL, IMPORT_RESULTS_HEADING, NAME_LABEL};
use studio_core::{
    Error, FileChooser, FolderDialog, IMPORT_NEEDS_PROJECT, ImportButton, KICAD_NOTE,
    PROJECT_FOLDERS, RunEvent, RunHandle, RunRequest, Runner,
};

/// Folder dialog that returns a fixed answer and counts calls.
struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

/// What the fake runner was asked to do; the test sets the end state.
#[derive(Default)]
struct Calls {
    starts: Vec<PathBuf>,
    stops: usize,
    /// Event `poll` returns while a run is active; `None` = still running.
    end: Option<RunEvent>,
    active: bool,
    setting: Option<PathBuf>,
}

/// In-process runner: no process, never blocks.
struct FakeRunner {
    calls: Arc<Mutex<Calls>>,
    last: RunEvent,
}

impl FakeRunner {
    fn new(calls: Arc<Mutex<Calls>>) -> Self {
        Self {
            calls,
            last: RunEvent::Idle,
        }
    }
}

impl Runner for FakeRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let mut calls = self.calls.lock().unwrap();
        if calls.active {
            return Err(Error::RunActive);
        }
        calls.starts.push(request.case.clone());
        calls.active = true;
        calls.end = None;
        let result = request.results_dir.join("fake.csv");
        self.last = RunEvent::Running;
        Ok(RunHandle {
            case: request.case,
            result,
        })
    }

    fn stop(&mut self) {
        let mut calls = self.calls.lock().unwrap();
        calls.stops += 1;
        if calls.active {
            calls.end = Some(RunEvent::Stopped);
        }
    }

    fn poll(&mut self) -> RunEvent {
        let mut calls = self.calls.lock().unwrap();
        if calls.active
            && let Some(end) = calls.end.clone()
        {
            calls.active = false;
            self.last = end;
        }
        self.last.clone()
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.calls.lock().unwrap().setting = setting;
    }
}

fn harness(answer: Option<&Path>, recent_file: Option<PathBuf>) -> Harness<'static, App> {
    let dialog = FakeDialog {
        answer: answer.map(Path::to_path_buf),
    };
    let app = App::new(
        Box::new(dialog),
        recent_file,
        None,
        Box::new(FakeRunner::new(Arc::default())),
    );
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
}

fn new_project(harness: &mut Harness<'_, App>, name: &str) {
    harness
        .get_by_role_and_label(Role::Button, "New project")
        .click();
    harness.run();
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text(name);
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Create")
        .click();
    harness.run();
}

#[test]
fn start_screen_creates_project_and_shows_tree() {
    let parent = tempfile::tempdir().unwrap();
    let recent = parent.path().join("config").join("studio-recent.toml");
    let mut harness = harness(Some(parent.path()), Some(recent.clone()));
    harness.get_by_role_and_label(Role::Button, "Open project");
    harness.get_by_label("Recent projects");

    new_project(&mut harness, "Fan control");

    let dir = parent.path().join("Fan control");
    assert_eq!(
        harness.state().workspace().project().map(|p| p.dir()),
        Some(dir.as_path())
    );
    assert_eq!(harness.get_all_by_label("Fan control").count(), 2);
    for folder in PROJECT_FOLDERS {
        harness.get_by_label(folder);
        assert!(dir.join(folder).is_dir());
    }
    assert!(fs::read_to_string(&recent).unwrap().contains("Fan control"));
}

#[test]
fn start_screen_opens_recent_project() {
    let parent = tempfile::tempdir().unwrap();
    let recent = parent.path().join("studio-recent.toml");
    {
        let mut harness = harness(Some(parent.path()), Some(recent.clone()));
        new_project(&mut harness, "p");
    }
    let mut harness = harness(None, Some(recent));
    let link = parent.path().join("p").display().to_string();
    harness.get_by_label(&link).click();
    harness.run();
    assert_eq!(
        harness.state().workspace().project().map(|p| p.name()),
        Some("p")
    );
}

#[test]
fn start_screen_errors_show_exact_text() {
    let parent = tempfile::tempdir().unwrap();
    let mut harness = harness(Some(parent.path()), None);
    new_project(&mut harness, "a/b");

    harness.get_by_label(
        "error STU010: invalid project name 'a/b': use 1 to 64 letters, digits, '-', '_' or space",
    );
    assert!(harness.state().workspace().project().is_none());
    assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);

    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    harness.run();
    assert!(harness.query_by_label(NAME_LABEL).is_none());
}

#[test]
fn start_screen_errors_open_without_project_file() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = harness(Some(folder.path()), None);
    harness
        .get_by_role_and_label(Role::Button, "Open project")
        .click();
    harness.run();
    harness.get_by_label(&format!(
        "error STU012: '{}' is not an LoHuWiKa Studio project (studio-project.toml missing)",
        folder.path().display()
    ));
    assert!(harness.state().workspace().project().is_none());
}

#[test]
fn start_screen_errors_close_project_shows_start_screen() {
    let parent = tempfile::tempdir().unwrap();
    let mut harness = harness(Some(parent.path()), None);
    new_project(&mut harness, "p");
    assert!(harness.query_by_label("Recent projects").is_none());

    harness.get_by_label("File").click();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Close project")
        .click();
    harness.run();
    assert!(harness.state().workspace().project().is_none());
    harness.get_by_label("Recent projects");
    harness.get_by_role_and_label(Role::Button, "New project");
}

#[test]
fn start_screen_marks_missing_recent_project() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    let recent = dir.path().join("studio-recent.toml");
    fs::write(
        &recent,
        format!(
            "projects = [{}]\n",
            toml_string(&gone.display().to_string())
        ),
    )
    .unwrap();
    let mut harness = harness(None, Some(recent.clone()));
    harness.get_by_label(&gone.display().to_string());
    harness.get_by_label("not found");

    harness
        .get_by_role_and_label(Role::Button, "Remove")
        .click();
    harness.run();
    assert!(harness.query_by_label("not found").is_none());
    assert!(
        !fs::read_to_string(&recent)
            .unwrap()
            .contains(&*gone.display().to_string())
    );
}

#[test]
fn dialog_cancel_changes_nothing() {
    let mut harness = harness(None, None);
    let before = harness.state().workspace().clone();
    for button in ["New project", "Open project"] {
        harness.get_by_role_and_label(Role::Button, button).click();
        harness.run();
        assert_eq!(*harness.state().workspace(), before, "{button}");
        assert!(harness.query_by_label(NAME_LABEL).is_none());
        assert!(harness.query_by_label_contains("error ").is_none());
    }
}

/// TOML basic string, enough for test paths.
fn toml_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Project with two cases, opened in the app; the fake runner's calls.
fn run_harness(
    settings_file: Option<PathBuf>,
) -> (tempfile::TempDir, Harness<'static, App>, Arc<Mutex<Calls>>) {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
    };
    let app = App::new(
        Box::new(dialog),
        None,
        settings_file,
        Box::new(FakeRunner::new(calls.clone())),
    );
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    new_project(&mut harness, "Runs");
    let cases = parent.path().join("Runs").join("cases");
    fs::write(cases.join("rc.cir"), "* rc\n").unwrap();
    fs::write(cases.join("buck.cir"), "* buck\n").unwrap();
    harness.run();
    (parent, harness, calls)
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run();
}

fn enabled(harness: &Harness<'_, App>, label: &str) -> bool {
    !harness
        .get_by_role_and_label(Role::Button, label)
        .accesskit_node()
        .is_disabled()
}

#[test]
fn run_does_not_block() {
    let (parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("Idle");
    assert!(!enabled(&harness, "Run"), "Run needs a case");
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let case = parent.path().join("Runs").join("cases").join("rc.cir");
    assert_eq!(calls.lock().unwrap().starts, [case]);
    harness.get_by_label("Running: rc.cir");
    // 60 frames while the engine runs: no frame waits for it.
    let start = std::time::Instant::now();
    for _ in 0..60 {
        harness.step();
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(10));
    harness.get_by_label("Running: rc.cir");
    assert!(!enabled(&harness, "Run"));
    assert!(enabled(&harness, "Stop"));
    click(&mut harness, "Stop");
    harness.get_by_label("Stopped");
    assert_eq!(calls.lock().unwrap().stops, 1);
    assert!(enabled(&harness, "Run"));
    assert!(!enabled(&harness, "Stop"));
}

#[test]
fn run_shows_result_and_failure() {
    let (parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("buck.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let results = parent.path().join("Runs").join("results");
    fs::write(results.join("buck-20261211T120000Z.csv"), "time\n").unwrap();
    calls.lock().unwrap().end = Some(RunEvent::Finished {
        result: results.join("buck-20261211T120000Z.csv"),
    });
    harness.run();
    harness.get_by_label("Finished: buck-20261211T120000Z.csv");
    harness.get_by_label("buck-20261211T120000Z.csv");
    click(&mut harness, "Run");
    calls.lock().unwrap().end = Some(RunEvent::Failed {
        error: Error::RunFailed {
            line: "boom".to_string(),
        },
    });
    harness.run();
    harness.get_by_label("Failed: error STU031: simulation failed: boom");
}

#[test]
fn run_start_error_shows_exact_text() {
    let (_parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    calls.lock().unwrap().active = true;
    click(&mut harness, "Run");
    harness.get_by_label("error STU032: a simulation is already running");
    harness.get_by_label("Idle");
}

#[test]
fn close_stops_run() {
    let (_parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    harness.get_by_label("File").click();
    harness.run();
    click(&mut harness, "Close project");
    assert_eq!(
        calls.lock().unwrap().stops,
        1,
        "close project stops the run"
    );
    drop(harness);
    // Closing Studio (the app is dropped) stops again; the runner ends the process.
    assert_eq!(calls.lock().unwrap().stops, 2);
}

#[test]
fn settings_save_engine_path() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("studio-settings.toml");
    let (_parent, mut harness, calls) = run_harness(Some(file.clone()));
    harness.get_by_label("File").click();
    harness.run();
    click(&mut harness, "Settings");
    let field = harness.get_by_role_and_label(Role::TextInput, ENGINE_LABEL);
    field.focus();
    field.type_text("/opt/lohuwika/lohuwika");
    harness.run();
    click(&mut harness, "Save");
    assert_eq!(
        harness.state().settings().lohuwika_path,
        Some(PathBuf::from("/opt/lohuwika/lohuwika"))
    );
    assert_eq!(
        calls.lock().unwrap().setting,
        Some(PathBuf::from("/opt/lohuwika/lohuwika"))
    );
    assert_eq!(
        studio_core::Settings::load(&file).lohuwika_path,
        Some(PathBuf::from("/opt/lohuwika/lohuwika"))
    );
}

/// File chooser that returns fixed files and counts calls. No native dialog.
struct FakeChooser {
    files: Vec<PathBuf>,
    calls: Arc<AtomicUsize>,
}

impl FileChooser for FakeChooser {
    fn pick_files(&mut self, _title: &str, _extensions: &[&str]) -> Vec<PathBuf> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.files.clone()
    }
}

const SCHEMATIC: &str = "(kicad_sch (version 20250114) (generator \"hand\"))\n";

/// Harness with project `p` open and a chooser returning `files`.
fn import_harness(parent: &Path, files: Vec<PathBuf>) -> (Harness<'static, App>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let chooser = FakeChooser {
        files,
        calls: Arc::clone(&calls),
    };
    let dialog = FakeDialog {
        answer: Some(parent.to_path_buf()),
    };
    let app = App::new(
        Box::new(dialog),
        None,
        None,
        Box::new(FakeRunner::new(Arc::default())),
    )
    .with_file_chooser(Box::new(chooser));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    new_project(&mut harness, "p");
    (harness, calls)
}

fn click_import(harness: &mut Harness<'_, App>, button: ImportButton) {
    harness
        .get_by_role_and_label(Role::Button, button.label())
        .click();
    harness.run();
}

fn source_files(parent: &Path, files: &[(&str, &str)]) -> Vec<PathBuf> {
    let source = parent.join("src");
    files
        .iter()
        .map(|(name, text)| {
            let path = source.join(name);
            if let Err(error) = fs::create_dir_all(&source).and_then(|()| fs::write(&path, text)) {
                unreachable!("cannot write '{}': {error}", path.display());
            }
            path
        })
        .collect()
}

#[test]
fn import_results_show_imported_and_renamed() {
    let parent = tempfile::tempdir().unwrap();
    let files = source_files(
        parent.path(),
        &[
            ("a.kicad_sch", SCHEMATIC),
            ("b.kicad_pcb", "(kicad_pcb)"),
            ("c.kicad_pro", "{}"),
        ],
    );
    let (mut harness, _) = import_harness(parent.path(), files);
    let kicad = parent.path().join("p").join("kicad");
    fs::write(kicad.join("a.kicad_sch"), "(kicad_sch)").unwrap();

    click_import(&mut harness, ImportButton::Kicad);

    harness.get_by_label(IMPORT_RESULTS_HEADING);
    harness.get_by_label("a.kicad_sch: renamed to a (2).kicad_sch");
    harness.get_by_label("b.kicad_pcb: imported");
    harness.get_by_label("c.kicad_pro: imported");
    assert_eq!(
        fs::read_to_string(kicad.join("a.kicad_sch")).unwrap(),
        "(kicad_sch)"
    );
    assert_eq!(
        fs::read_to_string(kicad.join("a (2).kicad_sch")).unwrap(),
        SCHEMATIC
    );
    // Tree entries.
    harness.get_by_label("a (2).kicad_sch");
    harness.get_by_label("b.kicad_pcb");
}

#[test]
fn import_results_bad_file_among_three() {
    let parent = tempfile::tempdir().unwrap();
    let files = source_files(
        parent.path(),
        &[
            ("a.kicad_sch", SCHEMATIC),
            ("bad.kicad_sch", "(kicad_sch (a)"),
            ("c.kicad_pcb", "(kicad_pcb)"),
        ],
    );
    let bad = files[1].clone();
    let (mut harness, _) = import_harness(parent.path(), files);

    click_import(&mut harness, ImportButton::Kicad);

    harness.get_by_label("a.kicad_sch: imported");
    harness.get_by_label(&format!(
        "bad.kicad_sch: rejected: error STU021: cannot import '{}': not a valid KiCad schematic file (unbalanced brackets at line 1)",
        bad.display()
    ));
    harness.get_by_label("c.kicad_pcb: imported");
    let workspace = harness.state().workspace();
    assert_eq!(workspace.project().map(|p| p.name()), Some("p"));
    assert!(workspace.error().is_none());
    let mut names: Vec<_> = fs::read_dir(parent.path().join("p").join("kicad"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["a.kicad_sch", "c.kicad_pcb"]);
    // The app still works: the buttons stay enabled.
    let button = harness.get_by_role_and_label(Role::Button, ImportButton::Case.label());
    assert!(!button.accesskit_node().is_disabled());
}

#[test]
fn kicad_entry_note_and_run_does_nothing() {
    let parent = tempfile::tempdir().unwrap();
    let files = source_files(parent.path(), &[("a.kicad_sch", SCHEMATIC)]);
    let (mut harness, _) = import_harness(parent.path(), files);
    click_import(&mut harness, ImportButton::Kicad);

    harness.get_by_label(KICAD_NOTE);
    let before = harness.state().workspace().clone();
    // Two "Run" buttons since studio#004: the case run (no case selected)
    // and the KiCad entry. Both are disabled; clicking does nothing.
    let runs: Vec<_> = harness
        .get_all_by_role_and_label(Role::Button, "Run")
        .collect();
    assert_eq!(runs.len(), 2);
    for run in runs {
        assert!(run.accesskit_node().is_disabled());
        run.click();
    }
    harness.run();
    assert_eq!(*harness.state().workspace(), before);
    assert!(harness.query_by_label_contains("error ").is_none());
    let results = parent.path().join("p").join("results");
    assert_eq!(fs::read_dir(results).unwrap().count(), 0);
}

#[test]
fn kicad_entry_note_not_shown_without_kicad_files() {
    let parent = tempfile::tempdir().unwrap();
    let (harness, _) = import_harness(parent.path(), Vec::new());
    assert!(harness.query_by_label(KICAD_NOTE).is_none());
    // Only the case run of studio#004, no Run at a KiCad entry.
    assert_eq!(
        harness
            .query_all_by_role_and_label(Role::Button, "Run")
            .count(),
        1
    );
}

#[test]
fn buttons_disabled_without_project() {
    let calls = Arc::new(AtomicUsize::new(0));
    let chooser = FakeChooser {
        files: vec![PathBuf::from("a.kicad_sch")],
        calls: Arc::clone(&calls),
    };
    let app = App::new(
        Box::new(FakeDialog { answer: None }),
        None,
        None,
        Box::new(FakeRunner::new(Arc::default())),
    )
    .with_file_chooser(Box::new(chooser));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    for button in ImportButton::ALL {
        let node = harness.get_by_role_and_label(Role::Button, button.label());
        assert!(node.accesskit_node().is_disabled(), "{}", button.label());
        node.click();
        harness.run();
        harness
            .get_by_role_and_label(Role::Button, button.label())
            .hover();
        harness.run();
        harness.get_by_label(IMPORT_NEEDS_PROJECT);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(harness.state().workspace().import_results().is_empty());
}

#[test]
fn buttons_disabled_without_project_core_error() {
    let mut workspace = studio_core::Workspace::new(None);
    let calls = Arc::new(AtomicUsize::new(0));
    let mut chooser = FakeChooser {
        files: vec![PathBuf::from("a.kicad_sch")],
        calls: Arc::clone(&calls),
    };
    let error = workspace
        .import(ImportButton::Kicad, &mut chooser)
        .unwrap_err();
    assert_eq!(error.code(), "STU024");
    assert_eq!(
        error.to_string(),
        "cannot import: open or create a project first"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn chooser_trait_used_for_two_files() {
    let parent = tempfile::tempdir().unwrap();
    let files = source_files(
        parent.path(),
        &[
            ("amp.cir", "* amp\n.end\n"),
            ("amp.lohuwika.toml", "name = \"amp\"\n"),
        ],
    );
    let (mut harness, calls) = import_harness(parent.path(), files);
    click_import(&mut harness, ImportButton::Case);

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    harness.get_by_label("amp.cir: imported");
    harness.get_by_label("amp.lohuwika.toml: imported");
    let cases = parent.path().join("p").join("cases");
    assert!(cases.join("amp.cir").is_file());
    assert!(cases.join("amp.lohuwika.toml").is_file());
}

#[test]
fn chooser_cancel_changes_nothing() {
    let parent = tempfile::tempdir().unwrap();
    let (mut harness, calls) = import_harness(parent.path(), Vec::new());
    let before = harness.state().workspace().clone();
    click_import(&mut harness, ImportButton::Library);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(*harness.state().workspace(), before);
    assert!(harness.query_by_label(IMPORT_RESULTS_HEADING).is_none());
}

// studio#026: a run belongs to its project.

/// Folder dialog whose answer the test changes between clicks.
struct SharedDialog(Arc<Mutex<Option<PathBuf>>>);

impl FolderDialog for SharedDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.0.lock().unwrap().clone()
    }
}

struct Switch {
    parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
    answer: Arc<Mutex<Option<PathBuf>>>,
}

/// Project `A` open with cases `rc.cir`, `buck.cir`, case `rc.cir`
/// selected; project `B` on disk with its own `rc.cir`.
fn switch_harness() -> Switch {
    let parent = tempfile::tempdir().unwrap();
    let answer = Arc::new(Mutex::new(Some(parent.path().to_path_buf())));
    let calls = Arc::new(Mutex::new(Calls::default()));
    let app = App::new(
        Box::new(SharedDialog(Arc::clone(&answer))),
        None,
        None,
        Box::new(FakeRunner::new(Arc::clone(&calls))),
    );
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    new_project(&mut harness, "A");
    let cases = parent.path().join("A").join("cases");
    fs::write(cases.join("rc.cir"), "* rc\n").unwrap();
    fs::write(cases.join("buck.cir"), "* buck\n").unwrap();
    let b = studio_core::Project::create(parent.path(), "B").unwrap();
    fs::write(b.dir().join("cases").join("rc.cir"), "* rc of B\n").unwrap();
    harness.run();
    harness.get_by_label("rc.cir").click();
    harness.run();
    assert!(enabled(&harness, "Run"));
    Switch {
        parent,
        harness,
        calls,
        answer,
    }
}

fn open_project_from_menu(switch: &mut Switch, dir: &Path) {
    *switch.answer.lock().unwrap() = Some(dir.to_path_buf());
    switch.harness.get_by_label("File").click();
    switch.harness.run();
    click(&mut switch.harness, "Open project");
}

fn project_dir(harness: &Harness<'_, App>) -> Option<PathBuf> {
    harness
        .state()
        .workspace()
        .project()
        .map(|p| p.dir().to_path_buf())
}

/// True when the case entry `name` shows as selected. The project tree
/// may list the same name as a plain label.
fn case_selected(harness: &Harness<'_, App>, name: &str) -> bool {
    harness.query_all_by_label(name).any(|node| {
        node.accesskit_node().toggled() == Some(eframe::egui::accesskit::Toggled::True)
            || node.accesskit_node().is_selected() == Some(true)
    })
}

/// C1: running run of A stops when B is opened.
#[test]
fn open_other_project_stops_run() {
    let mut s = switch_harness();
    click(&mut s.harness, "Run");
    s.harness.get_by_label("Running: rc.cir");
    let b = s.parent.path().join("B");
    open_project_from_menu(&mut s, &b);
    assert_eq!(project_dir(&s.harness), Some(b));
    assert_eq!(s.calls.lock().unwrap().stops, 1);
    assert!(s.harness.query_by_label_contains("Running: ").is_none());
    s.harness.get_by_label("Stopped");
}

/// C2, C3: after the switch no case is selected and Run starts nothing.
#[test]
fn open_other_project_clears_case_and_run_disabled() {
    let mut s = switch_harness();
    let b = s.parent.path().join("B");
    open_project_from_menu(&mut s, &b);
    assert_eq!(project_dir(&s.harness), Some(b.clone()));
    assert!(!enabled(&s.harness, "Run"));
    assert!(!case_selected(&s.harness, "rc.cir"));

    click(&mut s.harness, "Run");
    assert!(s.calls.lock().unwrap().starts.is_empty());
    assert_eq!(fs::read_dir(b.join("results")).unwrap().count(), 0);
    s.harness.get_by_label("Idle");
}

/// C4: open fails (STU012): A, its case and its run state stay.
#[test]
fn open_other_project_fails_keeps_case() {
    let mut s = switch_harness();
    let a = s.parent.path().join("A");
    let plain = s.parent.path().join("plain");
    fs::create_dir(&plain).unwrap();
    open_project_from_menu(&mut s, &plain);
    s.harness.get_by_label(&format!(
        "error STU012: '{}' is not an LoHuWiKa Studio project (studio-project.toml missing)",
        plain.display()
    ));
    assert_eq!(project_dir(&s.harness), Some(a.clone()));
    assert!(case_selected(&s.harness, "rc.cir"));
    assert!(enabled(&s.harness, "Run"));
    assert_eq!(s.calls.lock().unwrap().stops, 0);
    click(&mut s.harness, "Run");
    assert_eq!(
        s.calls.lock().unwrap().starts,
        [a.join("cases").join("rc.cir")]
    );
}

/// C5: running run of A stops when project C is created.
#[test]
fn new_project_while_running_stops_run() {
    let mut s = switch_harness();
    click(&mut s.harness, "Run");
    s.harness.get_by_label("Running: rc.cir");
    s.harness.get_by_label("File").click();
    s.harness.run();
    new_project(&mut s.harness, "C");
    assert_eq!(project_dir(&s.harness), Some(s.parent.path().join("C")));
    assert_eq!(s.calls.lock().unwrap().stops, 1);
    assert!(!enabled(&s.harness, "Run"));
    s.harness.get_by_label("Stopped");
}

/// Edge case: name dialog cancelled while A runs: nothing changes.
#[test]
fn new_project_cancelled_keeps_run() {
    let mut s = switch_harness();
    click(&mut s.harness, "Run");
    s.harness.get_by_label("File").click();
    s.harness.run();
    click(&mut s.harness, "New project");
    click(&mut s.harness, "Cancel");
    assert_eq!(project_dir(&s.harness), Some(s.parent.path().join("A")));
    assert_eq!(s.calls.lock().unwrap().stops, 0);
    s.harness.get_by_label("Running: rc.cir");
}
