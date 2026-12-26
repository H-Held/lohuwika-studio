// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! studio#006: CPU core slider in the run panel. Cores of the machine come
//! from a fixed [`CoreCount`]; the runner is an in-process fake that records
//! the core setting of every start.

use std::fs;
use std::num::{NonZeroU32, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::App;
use studio_core::{
    CORES_LABEL, CoreCount, Error, FolderDialog, NEXT_RUN_NOTE, PROJECT_FILE, RunEvent, RunHandle,
    RunRequest, Runner, Threads,
};

struct Answer(PathBuf);

impl FolderDialog for Answer {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

/// Cores of a pretend machine; `None`: `available_parallelism` failed.
struct FixedCores(Option<usize>);

impl CoreCount for FixedCores {
    fn cores(&self) -> Option<NonZeroUsize> {
        self.0.and_then(NonZeroUsize::new)
    }
}

#[derive(Default)]
struct Calls {
    /// Core setting of each start, in order.
    starts: Vec<Threads>,
    active: bool,
    end: bool,
}

/// Runner that keeps the core setting as `CliRunner` does: the value set
/// before `start` is the one of that run.
struct ThreadsRunner {
    calls: Arc<Mutex<Calls>>,
    threads: Threads,
    last: RunEvent,
}

impl Runner for ThreadsRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let mut calls = self.calls.lock().unwrap();
        if calls.active {
            return Err(Error::RunActive);
        }
        calls.starts.push(self.threads);
        calls.active = true;
        calls.end = false;
        self.last = RunEvent::Running;
        Ok(RunHandle {
            result: request.results_dir.join("fake.csv"),
            case: request.case,
        })
    }

    fn stop(&mut self) {
        self.calls.lock().unwrap().end = true;
    }

    fn poll(&mut self) -> RunEvent {
        let mut calls = self.calls.lock().unwrap();
        if calls.active && calls.end {
            calls.active = false;
            self.last = RunEvent::Stopped;
        }
        self.last.clone()
    }

    fn set_threads(&mut self, threads: Threads) {
        self.threads = threads;
    }
}

struct Setup {
    _parent: tempfile::TempDir,
    file: PathBuf,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
}

/// Project `P` with case `rc.cir` and the given `threads` line, opened in the
/// app on a machine with `cores` cores.
fn setup(threads: Option<&str>, cores: Option<usize>) -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("P");
    for folder in studio_core::PROJECT_FOLDERS {
        fs::create_dir_all(dir.join(folder)).unwrap();
    }
    let file = dir.join(PROJECT_FILE);
    let mut text = "studio_project_format = \"1.0\"\nname = \"P\"\n".to_string();
    if let Some(line) = threads {
        text.push_str(line);
        text.push('\n');
    }
    fs::write(&file, text).unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let runner = ThreadsRunner {
        calls: calls.clone(),
        threads: Threads::Auto,
        last: RunEvent::Idle,
    };
    let cases = dir.join("cases");
    let app = App::new(Box::new(Answer(dir)), None, None, Box::new(runner))
        .with_core_count(Box::new(FixedCores(cores)));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Open project")
        .click();
    harness.run();
    assert!(harness.state().workspace().project().is_some());
    // After the open: the project tree lists folders as they were then, so
    // only the case list shows the case.
    fs::write(cases.join("rc.cir"), "* rc\n").unwrap();
    harness.run();
    Setup {
        _parent: parent,
        file,
        harness,
        calls,
    }
}

fn count(n: u32) -> Threads {
    Threads::Count(NonZeroU32::new(n).unwrap())
}

/// Value, lowest and highest position of the core slider.
fn slider(harness: &Harness<'_, App>) -> (f64, f64, f64) {
    let node = harness.get_by_role_and_label(Role::Slider, CORES_LABEL);
    let node = node.accesskit_node();
    (
        node.numeric_value().unwrap(),
        node.min_numeric_value().unwrap(),
        node.max_numeric_value().unwrap(),
    )
}

fn set_slider(harness: &mut Harness<'_, App>, value: f64) {
    harness
        .get_by_role_and_label(Role::Slider, CORES_LABEL)
        .set_value_accesskit(value);
    harness.run();
}

fn has_label(harness: &Harness<'_, App>, text: &str) -> bool {
    harness.query_by_label(text).is_some()
}

fn threads_lines(file: &Path) -> Vec<String> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("threads"))
        .map(str::to_string)
        .collect()
}

fn run(s: &mut Setup) {
    s.harness.get_by_label("rc.cir").click();
    s.harness.run();
    s.harness.get_by_role_and_label(Role::Button, "Run").click();
    s.harness.run();
}

fn end_run(s: &mut Setup) {
    s.calls.lock().unwrap().end = true;
    s.harness.run();
}

/// C5: positions Auto and 1 to 8; label `8 cores available`; moving to 3
/// saves `threads = 3`, and the next run gets 3.
#[test]
fn core_slider() {
    let mut s = setup(None, Some(8));
    assert_eq!(slider(&s.harness), (0.0, 0.0, 8.0));
    assert!(has_label(&s.harness, "Auto (8 cores available)"));
    for n in 1..=8_u32 {
        set_slider(&mut s.harness, f64::from(n));
        assert_eq!(slider(&s.harness).0, f64::from(n));
        assert!(has_label(&s.harness, &format!("{n} (8 cores available)")));
        assert_eq!(threads_lines(&s.file), [format!("threads = {n}")]);
    }
    set_slider(&mut s.harness, 0.0);
    assert!(has_label(&s.harness, "Auto (8 cores available)"));
    assert_eq!(threads_lines(&s.file), Vec::<String>::new());
    set_slider(&mut s.harness, 3.0);
    assert_eq!(threads_lines(&s.file), ["threads = 3"]);
    assert!(has_label(&s.harness, "3 (8 cores available)"));
    run(&mut s);
    assert_eq!(s.calls.lock().unwrap().starts, [count(3)]);
    assert_eq!(
        studio_core::Project::open(s.file.parent().unwrap())
            .unwrap()
            .threads(),
        count(3)
    );
}

/// C6: 0 and 9 cannot be reached; an unknown core count gives only Auto and 1.
#[test]
fn core_slider_bounds() {
    let mut s = setup(None, Some(8));
    set_slider(&mut s.harness, 9.0);
    assert_eq!(slider(&s.harness).0, 8.0);
    assert_eq!(threads_lines(&s.file), ["threads = 8"]);
    set_slider(&mut s.harness, -1.0);
    assert_eq!(slider(&s.harness).0, 0.0);
    assert_eq!(threads_lines(&s.file), Vec::<String>::new(), "Auto, not 0");
    run(&mut s);
    assert_eq!(s.calls.lock().unwrap().starts, [Threads::Auto]);

    let mut s = setup(None, None);
    assert_eq!(slider(&s.harness), (0.0, 0.0, 1.0));
    assert!(has_label(&s.harness, "Auto (number of cores unknown)"));
    set_slider(&mut s.harness, 5.0);
    assert_eq!(slider(&s.harness).0, 1.0);
    assert_eq!(threads_lines(&s.file), ["threads = 1"]);
}

/// C7: a change during a run applies to the next run; the GUI says so.
#[test]
fn change_during_run() {
    let mut s = setup(Some("threads = 2"), Some(8));
    assert!(!has_label(&s.harness, NEXT_RUN_NOTE), "no note while idle");
    run(&mut s);
    assert!(has_label(&s.harness, NEXT_RUN_NOTE));
    set_slider(&mut s.harness, 5.0);
    assert_eq!(threads_lines(&s.file), ["threads = 5"]);
    assert_eq!(
        s.calls.lock().unwrap().starts,
        [count(2)],
        "running run keeps 2"
    );
    end_run(&mut s);
    assert!(!has_label(&s.harness, NEXT_RUN_NOTE));
    s.harness.get_by_role_and_label(Role::Button, "Run").click();
    s.harness.run();
    assert_eq!(s.calls.lock().unwrap().starts, [count(2), count(5)]);
}

/// C8: saved 64 on 8 cores: exact text, slider at 8, file unchanged; runs get 8.
#[test]
fn saved_above_cores() {
    let mut s = setup(Some("threads = 64"), Some(8));
    let before = fs::read(&s.file).unwrap();
    s.harness
        .get_by_label("Saved value 64 is higher than the 8 cores here, using 8.");
    assert_eq!(slider(&s.harness).0, 8.0);
    assert!(has_label(&s.harness, "8 (8 cores available)"));
    for _ in 0..10 {
        s.harness.step();
    }
    run(&mut s);
    assert_eq!(fs::read(&s.file).unwrap(), before);
    assert_eq!(s.calls.lock().unwrap().starts, [count(8)]);
    // Moving the slider saves the new value; the text goes away.
    end_run(&mut s);
    set_slider(&mut s.harness, 6.0);
    assert_eq!(threads_lines(&s.file), ["threads = 6"]);
    assert!(
        s.harness
            .query_by_label("Saved value 64 is higher than the 8 cores here, using 8.")
            .is_none()
    );
}

/// C13: saved 4 on 8 cores: slider at 4, no warning, file unchanged.
#[test]
fn saved_within_cores() {
    let mut s = setup(Some("threads = 4"), Some(8));
    let before = fs::read(&s.file).unwrap();
    assert_eq!(slider(&s.harness).0, 4.0);
    assert!(has_label(&s.harness, "4 (8 cores available)"));
    assert!(
        s.harness
            .query_all_by_label_contains("is higher than the")
            .next()
            .is_none()
    );
    run(&mut s);
    assert_eq!(fs::read(&s.file).unwrap(), before);
    assert_eq!(s.calls.lock().unwrap().starts, [count(4)]);
}

/// STU051 in the GUI: invalid value, project opens with Auto, file unchanged.
#[test]
fn saved_invalid_shows_stu051() {
    let mut s = setup(Some("threads = \"abc\""), Some(8));
    let before = fs::read(&s.file).unwrap();
    s.harness.get_by_label(
        "error STU051: invalid threads value 'abc' in studio-project.toml: use \"auto\" or a whole number from 1",
    );
    assert_eq!(slider(&s.harness).0, 0.0);
    run(&mut s);
    assert_eq!(fs::read(&s.file).unwrap(), before);
    assert_eq!(s.calls.lock().unwrap().starts, [Threads::Auto]);
}

/// STU014: read-only project file: the value is used for this session, the
/// error is shown once, the file keeps its bytes.
#[test]
fn saved_read_only_shows_stu014_once() {
    let mut s = setup(Some("threads = 2"), Some(8));
    let mut permissions = fs::metadata(&s.file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&s.file, permissions.clone()).unwrap();
    // As root (Docker, many CI runners) a read-only file stays writable;
    // the save error cannot occur there (as studio#023).
    if fs::OpenOptions::new().append(true).open(&s.file).is_ok() {
        println!("skipped: file writable (root?)");
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&s.file, permissions).unwrap();
        return;
    }
    let before = fs::read(&s.file).unwrap();
    set_slider(&mut s.harness, 3.0);
    set_slider(&mut s.harness, 5.0);
    let prefix = format!("error STU014: cannot write '{}': ", s.file.display());
    assert_eq!(
        s.harness.query_all_by_label_contains(&prefix).count(),
        1,
        "shown once"
    );
    assert_eq!(slider(&s.harness).0, 5.0);
    run(&mut s);
    assert_eq!(s.calls.lock().unwrap().starts, [count(5)]);
    assert_eq!(fs::read(&s.file).unwrap(), before);
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&s.file, permissions).unwrap();
}
