// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the report view (studio#021). The engine is an in-process
//! fake: process handling is tested in `studio-core` (`tests/report.rs`,
//! with `fake-engine`).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::Vec2;
use eframe::egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{
    AUTO_REGENERATE, App, EXPORT_PDF, NAME_LABEL, OPEN_PDF, PdfOpener, REPORT_BUTTON,
    REPORT_HEADING, SEARCH_CHECKS, SELECT_ALL, SELECT_NONE,
};
use studio_core::{
    CaseChecker, CheckOutcome, Error, FolderDialog, RUN_FIRST, ReportEnd, ReportEngine, ReportJob,
    RunEvent, RunHandle, RunRequest, Runner, read_selection,
};

struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

struct NoRunner;

impl Runner for NoRunner {
    fn start(&mut self, _request: RunRequest) -> Result<RunHandle, Error> {
        Err(Error::RunActive)
    }

    fn stop(&mut self) {}

    fn poll(&mut self) -> RunEvent {
        RunEvent::Idle
    }
}

struct NoCheck;

impl CaseChecker for NoCheck {
    fn offered(&self) -> bool {
        false
    }

    fn check(&self, _case: &Path) -> Result<CheckOutcome, Error> {
        Ok(CheckOutcome {
            success: true,
            stderr: String::new(),
        })
    }
}

const LIST: &str = "ripple\tresults/a.json\nvmax\tresults/a.json\nlayout.drc\tboard.json\n";

/// What the fake engine got and does.
#[derive(Default)]
struct Calls {
    /// End of `--list-checks` and `--pdf`; none: it runs until stopped.
    ends: HashMap<ReportJob, ReportEnd>,
    /// Lines the next `lines(Watch)` gives.
    watch_lines: Vec<String>,
    started: Vec<(ReportJob, Vec<OsString>)>,
    stops: Vec<ReportJob>,
    opened: Vec<PathBuf>,
}

struct FakeEngine {
    calls: Arc<Mutex<Calls>>,
    running: Vec<ReportJob>,
}

impl ReportEngine for FakeEngine {
    fn start(&mut self, job: ReportJob, args: &[OsString]) -> Result<(), Error> {
        if job != ReportJob::List
            && let Some(at) = args.iter().position(|a| a == "--pdf")
        {
            fs::write(&args[at + 1], "%PDF-1.7\n").unwrap();
        }
        self.calls
            .lock()
            .unwrap()
            .started
            .push((job, args.to_vec()));
        self.running.push(job);
        Ok(())
    }

    fn stop(&mut self, job: ReportJob) {
        if self.running.contains(&job) {
            self.calls.lock().unwrap().stops.push(job);
        }
        self.running.retain(|j| *j != job);
    }

    fn lines(&mut self, job: ReportJob) -> Vec<String> {
        if job == ReportJob::Watch && self.running.contains(&job) {
            return std::mem::take(&mut self.calls.lock().unwrap().watch_lines);
        }
        Vec::new()
    }

    fn poll(&mut self, job: ReportJob) -> Option<ReportEnd> {
        if !self.running.contains(&job) {
            return None;
        }
        let end = self.calls.lock().unwrap().ends.get(&job).cloned()?;
        self.running.retain(|j| *j != job);
        Some(end)
    }

    fn version(&mut self) -> Option<String> {
        Some("0.1.0-old".to_string())
    }
}

struct FakeOpener {
    calls: Arc<Mutex<Calls>>,
}

impl PdfOpener for FakeOpener {
    fn open(&mut self, pdf: &Path) -> Result<(), Error> {
        self.calls.lock().unwrap().opened.push(pdf.to_path_buf());
        Ok(())
    }
}

fn end(code: i32, stdout: &str, stderr: &str) -> ReportEnd {
    ReportEnd {
        exit_code: Some(code),
        stdout: stdout.to_string(),
        stderr: stderr.to_string(),
        stopped: false,
    }
}

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
    project: PathBuf,
}

/// Project "Rep" with one case and one run report; `list`: end of
/// `--list-checks`. Report panel opened.
fn setup(list: ReportEnd) -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    calls.lock().unwrap().ends.insert(ReportJob::List, list);
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(NoRunner),
    )
    .with_case_checker(Arc::new(NoCheck))
    .with_report_engine(Box::new(FakeEngine {
        calls: Arc::clone(&calls),
        running: Vec::new(),
    }))
    .with_pdf_opener(Box::new(FakeOpener {
        calls: Arc::clone(&calls),
    }));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.run();
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Rep");
    harness.run();
    click(&mut harness, "Create");
    let project = parent.path().join("Rep");
    fs::write(project.join("cases/a.cir"), "* a\n").unwrap();
    fs::write(project.join("results/a-20261225T100000Z.json"), "{}").unwrap();
    settle(&mut harness);
    click(&mut harness, REPORT_BUTTON);
    Setup {
        _parent: parent,
        harness,
        calls,
        project,
    }
}

fn settle(harness: &mut Harness<'_, App>) {
    harness.run_steps(8);
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    settle(harness);
}

fn toggle(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::CheckBox, label).click();
    settle(harness);
}

fn checked(harness: &Harness<'_, App>, label: &str) -> bool {
    harness
        .get_by_role_and_label(Role::CheckBox, label)
        .accesskit_node()
        .toggled()
        == Some(Toggled::True)
}

fn wait_until(harness: &mut Harness<'static, App>, what: &str, done: impl Fn(&App) -> bool) {
    let start = Instant::now();
    while !done(harness.state()) {
        assert!(start.elapsed() < Duration::from_secs(10), "timeout: {what}");
        harness.step();
    }
    settle(harness);
}

fn ok_list() -> ReportEnd {
    end(0, LIST, "")
}

/// C1: the checklist equals `--list-checks`, grouped by source.
#[test]
fn checklist_shows_every_check_by_source() {
    let s = setup(ok_list());
    let h = &s.harness;
    h.get_by_label(REPORT_HEADING);
    h.get_by_label("results/a.json");
    h.get_by_label("board.json");
    for name in ["ripple", "vmax", "layout.drc"] {
        assert!(checked(h, name), "{name}");
    }
    let calls = s.calls.lock().unwrap();
    let (job, args) = &calls.started[0];
    assert_eq!(*job, ReportJob::List);
    assert_eq!(args[0], "report");
    assert_eq!(args[1], s.project.join("Rep.lohuwika.toml").as_os_str());
    assert_eq!(args[2], "--list-checks");
}

/// C9: `--list-checks` exit 1: error text, no checklist.
#[test]
fn list_error_is_shown_and_list_empty() {
    let s = setup(end(
        1,
        "",
        "error E1305: cannot read report source 'x.json': not found\n",
    ));
    s.harness.get_by_label(
        "error STU211: lohuwika report failed: error E1305: cannot read report source 'x.json': not found",
    );
    assert!(s.harness.query_by_label("vmax").is_none());
    assert!(
        s.harness
            .get_by_role_and_label(Role::Button, EXPORT_PDF)
            .accesskit_node()
            .is_disabled()
    );
}

/// C2, C8: deselect two, then select all: `exclude` written and removed.
#[test]
fn selection_goes_to_the_project_file() {
    let mut s = setup(ok_list());
    toggle(&mut s.harness, "ripple");
    toggle(&mut s.harness, "layout.drc");
    let file = s.project.join("Rep.lohuwika.toml");
    let selection = read_selection(&file).unwrap();
    // Order of the clicks; names that were already excluded stay first.
    assert_eq!(selection.exclude, ["ripple", "layout.drc"]);
    assert!(!checked(&s.harness, "ripple"));
    assert!(checked(&s.harness, "vmax"));
    click(&mut s.harness, SELECT_ALL);
    let text = fs::read_to_string(&file).unwrap();
    assert!(!text.contains("exclude"), "{text}");
    assert!(text.contains("sources = [\"results/a-20261225T100000Z.json\"]"));
    assert!(checked(&s.harness, "ripple"));
}

/// R1: search narrows the list; "Select none" acts on the shown checks only.
#[test]
fn search_and_select_none_on_shown_checks() {
    let mut s = setup(ok_list());
    let field = s
        .harness
        .get_by_role_and_label(Role::TextInput, SEARCH_CHECKS);
    field.focus();
    field.type_text("V");
    settle(&mut s.harness);
    assert!(s.harness.query_by_label("ripple").is_none());
    assert!(s.harness.query_by_label("layout.drc").is_none());
    click(&mut s.harness, SELECT_NONE);
    let selection = read_selection(&s.project.join("Rep.lohuwika.toml")).unwrap();
    assert_eq!(selection.exclude, ["vmax"]);
    assert_eq!(s.harness.state().report().session().selected_count(), 2);
}

/// C3: Export PDF: status shows the line with the path; Open opens it.
#[test]
fn export_then_open() {
    let mut s = setup(ok_list());
    let pdf = s.project.join("results/report.pdf");
    let line = format!("report: wrote {} (3 checks, 0 FAIL)", pdf.display());
    s.calls
        .lock()
        .unwrap()
        .ends
        .insert(ReportJob::Export, end(0, &format!("{line}\n"), ""));
    assert!(
        s.harness
            .get_by_role_and_label(Role::Button, OPEN_PDF)
            .accesskit_node()
            .is_disabled()
    );
    // The fake gives its stdout only as the end: the status line comes from it.
    click(&mut s.harness, EXPORT_PDF);
    s.harness.get_by_label(&line);
    click(&mut s.harness, OPEN_PDF);
    assert_eq!(s.calls.lock().unwrap().opened, [pdf]);
}

/// C4: no results: `Run the project first`, export disabled.
#[test]
fn no_results_disables_export() {
    let s = setup(end(
        1,
        "",
        "error E1302: no check results found; run the project first\n",
    ));
    s.harness.get_by_label(RUN_FIRST);
    assert!(
        s.harness
            .get_by_role_and_label(Role::Button, EXPORT_PDF)
            .accesskit_node()
            .is_disabled()
    );
}

/// C7: LoHuWiKa without `report`: STU210.
#[test]
fn old_lohuwika_stu210() {
    let s = setup(end(
        2,
        "",
        "lohuwika: error: unknown command 'report'\nRun 'lohuwika --help' for usage.\n",
    ));
    s.harness.get_by_label(
        "error STU210: lohuwika 0.1.0-old has no report command; need LoHuWiKa with ticket 096",
    );
}

/// C5, C6: Auto-regenerate shows the last line; off stops the process.
#[test]
fn auto_regenerate_on_and_off() {
    let mut s = setup(ok_list());
    toggle(&mut s.harness, AUTO_REGENERATE);
    assert!(checked(&s.harness, AUTO_REGENERATE));
    let line = "report: regenerated report.pdf (3 checks, 1 FAIL)".to_string();
    s.calls.lock().unwrap().watch_lines = vec![
        "report: wrote report.pdf (3 checks, 0 FAIL)".to_string(),
        line.clone(),
    ];
    wait_until(&mut s.harness, "watch line", |app| {
        app.report().status() == line
    });
    s.harness.get_by_label(&line);
    assert!(
        s.harness
            .get_by_role_and_label(Role::Button, EXPORT_PDF)
            .accesskit_node()
            .is_disabled()
    );
    toggle(&mut s.harness, AUTO_REGENERATE);
    assert!(!checked(&s.harness, AUTO_REGENERATE));
    assert_eq!(s.calls.lock().unwrap().stops, [ReportJob::Watch]);
    assert!(s.harness.query_by_label(&line).is_none());
}
