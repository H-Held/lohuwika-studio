// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the test runner view (studio#019). The engine is an
//! in-process fake: process handling is tested in `studio-core`
//! (`tests/project_tests.rs`, with `fake-engine`).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use eframe::egui::epaint::{Shape, TextShape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use lohuwika_studio::{
    App, FOCUS_SPAN, NAME_LABEL, OPEN_AT_FAILURE, PASS_COLOR, RUN_ALL, RUN_SELECTED, STOP_TESTS,
    TEST_COLUMNS, TESTS_BUTTON, TESTS_HEADING, duration_text,
};
use studio_core::{
    CaseChecker, CheckOutcome, Error, FolderDialog, NO_TESTS, RunEvent, RunHandle, RunRequest,
    Runner, TestEnd, TestEngine, TestRequest, TestStatus,
};

struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

/// Case runner that never runs: the tests here use the test engine only.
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

/// Result CSV the fake writes: 11 samples, 0 to 1 ms, step 0.1 ms.
const CSV: &str = "time,v(in),v(out),i(r1)\n0,5,0,0\n1e-4,5,0.5,1e-3\n2e-4,5,1,2e-3\n3e-4,5,1.5,3e-3\n4e-4,5,2,4e-3\n5e-4,5,2.5,5e-3\n6e-4,5,3,6e-3\n7e-4,5,3.5,7e-3\n8e-4,5,4,8e-3\n9e-4,5,4.5,9e-3\n1e-3,5,5,1e-2\n";

const STEP: f64 = 1e-4;

/// What the fake engine got and does.
#[derive(Default)]
struct Calls {
    /// End per test name; a name without one runs until stopped.
    ends: HashMap<String, TestEnd>,
    requests: Vec<TestRequest>,
    stops: usize,
}

struct FakeEngine {
    calls: Arc<Mutex<Calls>>,
    running: Option<String>,
    stopped: bool,
}

impl TestEngine for FakeEngine {
    fn start(&mut self, request: &TestRequest) -> Result<(), Error> {
        fs::write(&request.result, CSV).unwrap();
        self.calls.lock().unwrap().requests.push(request.clone());
        self.running = Some(request.name.clone());
        self.stopped = false;
        Ok(())
    }

    fn stop(&mut self) {
        self.calls.lock().unwrap().stops += 1;
        self.stopped = true;
    }

    fn poll(&mut self) -> Option<TestEnd> {
        let name = self.running.clone()?;
        if self.stopped {
            self.running = None;
            return Some(TestEnd {
                exit_code: None,
                stdout: String::new(),
                stderr: String::new(),
                stopped: true,
                elapsed: Duration::from_millis(5),
            });
        }
        let end = self.calls.lock().unwrap().ends.get(&name).cloned()?;
        self.running = None;
        Some(end)
    }
}

fn json(name: &str, status: &str, failure: &str) -> String {
    format!(
        r#"{{"test_report_version":"1.0","tests":[{{"name":"{name}","status":"{status}","duration_ms":12,"failure":{failure}}}]}}"#
    )
}

fn pass(name: &str) -> TestEnd {
    TestEnd {
        exit_code: Some(0),
        stdout: json(name, "pass", "null"),
        stderr: String::new(),
        stopped: false,
        elapsed: Duration::from_millis(20),
    }
}

/// Failing check `v(out) max` at 0.5 ms, value 2.5 V.
fn fail(name: &str) -> TestEnd {
    TestEnd {
        exit_code: Some(3),
        stdout: json(
            name,
            "fail",
            r#"{"check":"v(out) max","probe":"v(out)","value":2.5,"unit":"V","time":5e-4}"#,
        ),
        stderr: String::new(),
        stopped: false,
        elapsed: Duration::from_millis(20),
    }
}

fn crash(code: i32) -> TestEnd {
    TestEnd {
        exit_code: Some(code),
        stdout: String::new(),
        stderr: "lohuwika: test start\nthread 'main' panicked at solver.rs:7\n".to_string(),
        stopped: false,
        elapsed: Duration::from_millis(20),
    }
}

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
    project: PathBuf,
}

/// Project "Tst" with `tests` (`(name, expect probes)`) in
/// `tst.lohuwika.toml` (none: no file) and `threads`; Tests panel opened.
fn setup(tests: Option<&[&str]>, threads: Option<&str>) -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(NoRunner),
    )
    .with_case_checker(Arc::new(NoCheck))
    .with_test_engine(Box::new(FakeEngine {
        calls: Arc::clone(&calls),
        running: None,
        stopped: false,
    }));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.run();
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Tst");
    harness.run();
    click(&mut harness, "Create");
    let project = parent.path().join("Tst");
    if let Some(tests) = tests {
        let mut text = String::from("netlist = \"board.cir\"\n");
        for name in tests {
            text.push_str(&format!(
                "\n[[tests]]\nname = \"{name}\"\nexpect = [{{ probe = \"v(out)\", at = \"0.5 ms\", max = \"2 V\" }}, {{ probe = \"v(in)\", over = \"0..1 ms\", min = \"4 V\" }}]\n"
            ));
        }
        fs::write(project.join("tst.lohuwika.toml"), text).unwrap();
    }
    if let Some(line) = threads {
        let file = project.join("studio-project.toml");
        let text = fs::read_to_string(&file).unwrap();
        fs::write(&file, format!("{text}{line}\n")).unwrap();
    }
    harness.run();
    click(&mut harness, TESTS_BUTTON);
    Setup {
        _parent: parent,
        harness,
        calls,
        project,
    }
}

/// Runs frames until `done` holds; fails after 10 s.
fn wait_until(harness: &mut Harness<'static, App>, what: &str, done: impl Fn(&App) -> bool) {
    let start = Instant::now();
    while !done(harness.state()) {
        assert!(start.elapsed() < Duration::from_secs(10), "timeout: {what}");
        std::thread::yield_now();
        harness.step();
    }
    settle(harness);
}

/// Fixed number of frames: the table relayouts for a few frames when texts
/// change, so `Harness::run` may stop with "exceeded max_steps".
fn settle(harness: &mut Harness<'_, App>) {
    harness.run_steps(8);
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    settle(harness);
}

fn statuses(app: &App) -> Vec<TestStatus> {
    app.tests()
        .session()
        .rows()
        .iter()
        .map(|r| r.status)
        .collect()
}

fn set_ends(s: &Setup, ends: Vec<(&str, TestEnd)>) {
    let mut calls = s.calls.lock().unwrap();
    for (name, end) in ends {
        calls.ends.insert(name.to_string(), end);
    }
}

/// Runs all three standard tests to their end: pass, fail, pass.
fn run_three(s: &mut Setup) {
    set_ends(
        s,
        vec![
            ("supply ok", pass("supply ok")),
            ("output limit", fail("output limit")),
            ("start up", pass("start up")),
        ],
    );
    click(&mut s.harness, RUN_ALL);
    wait_until(&mut s.harness, "tests done", |app| {
        !app.tests().session().is_running()
    });
}

const THREE: [&str; 3] = ["supply ok", "output limit", "start up"];

/// C1: three tests, Run all: three rows with final statuses.
#[test]
fn run_all_three_rows() {
    let mut s = setup(Some(&THREE), None);
    let h = &s.harness;
    h.get_by_label(TESTS_HEADING);
    for name in THREE {
        h.get_by_label(name);
    }
    assert_eq!(h.query_all_by_label("not run").count(), 3);
    run_three(&mut s);
    let h = &s.harness;
    for head in TEST_COLUMNS {
        h.get_by_label(head);
    }
    assert_eq!(
        statuses(h.state()),
        [TestStatus::Pass, TestStatus::Fail, TestStatus::Pass]
    );
    assert!(statuses(h.state()).iter().all(|s| s.is_final()));
    assert_eq!(h.query_all_by_label("pass").count(), 2);
    assert_eq!(h.query_all_by_label("fail").count(), 1);
    h.get_by_label("v(out) max");
    h.get_by_label("2.5 V");
    assert_eq!(h.query_all_by_label("0.012 s").count(), 3);
    assert_eq!(s.calls.lock().unwrap().requests.len(), 3);
}

/// C2: project without tests: the exact text, no Run all.
#[test]
fn no_tests_text() {
    let s = setup(None, None);
    s.harness.get_by_label("No [[tests]] in this project");
    assert_eq!(NO_TESTS, "No [[tests]] in this project");
    assert!(s.harness.query_by_label(TEST_COLUMNS[1]).is_none());
    // A project file without [[tests]]: same text.
    let s = setup(Some(&[]), None);
    s.harness.get_by_label(NO_TESTS);
}

/// Invalid project file: STU190 in the panel.
#[test]
fn bad_tests_file_stu190() {
    let mut s = setup(None, None);
    let file = s.project.join("tst.lohuwika.toml");
    fs::write(&file, "[[tests]]\nmax = 1\n").unwrap();
    click(&mut s.harness, TESTS_BUTTON);
    click(&mut s.harness, TESTS_BUTTON);
    s.harness.get_by_label(&format!(
        "error STU190: cannot read tests in {}: test 1 has no name",
        file.display()
    ));
    assert!(s.harness.query_by_label(NO_TESTS).is_none());
}

/// C4: engine crashes on test 2: row 2 `error` with exit code and the last
/// stderr line; tests 1 and 3 finish.
#[test]
fn crash_on_test_2() {
    let mut s = setup(Some(&THREE), None);
    set_ends(
        &s,
        vec![
            ("supply ok", pass("supply ok")),
            ("output limit", crash(101)),
            ("start up", pass("start up")),
        ],
    );
    click(&mut s.harness, RUN_ALL);
    wait_until(&mut s.harness, "tests done", |app| {
        !app.tests().session().is_running()
    });
    assert_eq!(
        statuses(s.harness.state()),
        [TestStatus::Pass, TestStatus::Error, TestStatus::Pass]
    );
    s.harness.get_by_label("error");
    s.harness
        .get_by_label("exit code 101: thread 'main' panicked at solver.rs:7");
}

/// Exit 1 with a test in `error` (docs/api/test.md): the JSON is read, the
/// row shows the engine message.
#[test]
fn error_test_shows_message() {
    let mut s = setup(Some(&THREE), None);
    let message = "E1442 unknown probe 'v(vbus)' in test 'output limit'";
    let mut error = pass("output limit");
    error.exit_code = Some(1);
    error.stdout = format!(
        r#"{{"test_report_version":"1.0","tests":[{{"name":"output limit","status":"error","duration_ms":3,"failure":null,"message":"{message}"}}]}}"#
    );
    set_ends(
        &s,
        vec![
            ("supply ok", pass("supply ok")),
            ("output limit", error),
            ("start up", pass("start up")),
        ],
    );
    click(&mut s.harness, RUN_ALL);
    wait_until(&mut s.harness, "tests done", |app| {
        !app.tests().session().is_running()
    });
    assert_eq!(
        statuses(s.harness.state()),
        [TestStatus::Pass, TestStatus::Error, TestStatus::Pass]
    );
    s.harness.get_by_label(message);
}

/// C5: click on the failing row: waveform at the failing time (±1 sample),
/// probed signals only.
#[test]
fn click_failing_row_opens_waveform() {
    let mut s = setup(Some(&THREE), None);
    run_three(&mut s);
    assert!(s.harness.state().waveform().file().is_none());
    s.harness.get_by_label("output limit").click();
    settle(&mut s.harness);
    let app = s.harness.state();
    let row = &app.tests().session().rows()[1];
    let wave = app.waveform();
    assert_eq!(wave.file(), row.result.as_deref());
    let view = wave.view().unwrap();
    let t = view.cursor(0).unwrap();
    assert!((t - 5e-4).abs() <= STEP, "cursor {t}");
    let (start, end) = view.range();
    assert!(start <= 5e-4 && 5e-4 <= end);
    assert!((end - start) <= 1e-3 * FOCUS_SPAN + 1e-12);
    let names: Vec<&str> = wave
        .waveform()
        .unwrap()
        .signals
        .iter()
        .zip(wave.shown())
        .filter(|(_, on)| **on)
        .map(|(sig, _)| sig.name.as_str())
        .collect();
    assert_eq!(names, ["v(in)", "v(out)"]);
    assert_eq!(
        app.tests().selected().iter().copied().collect::<Vec<_>>(),
        [1]
    );
    let field = s
        .harness
        .get_by_role_and_label(Role::TextInput, lohuwika_studio::CURSOR_LABELS[0]);
    assert_eq!(field.value().as_deref(), Some("0.0005"));
}

/// C9: click on a passing row: no waveform, the row only selected.
#[test]
fn click_passing_row_only_selects() {
    let mut s = setup(Some(&THREE), None);
    run_three(&mut s);
    s.harness.get_by_label("supply ok").click();
    settle(&mut s.harness);
    let app = s.harness.state();
    assert!(app.waveform().file().is_none());
    assert_eq!(
        app.tests().selected().iter().copied().collect::<Vec<_>>(),
        [0]
    );
    // A not-run row also only selects.
    s.harness.get_by_label("start up").click();
    settle(&mut s.harness);
    assert!(s.harness.state().waveform().file().is_none());
}

/// R1: Run selected runs only the selected row.
#[test]
fn run_selected_only() {
    let mut s = setup(Some(&THREE), None);
    set_ends(&s, vec![("start up", pass("start up"))]);
    s.harness.get_by_label("start up").click();
    settle(&mut s.harness);
    // Last row: not covered by a scroll bar (found 2026-12-14).
    let selected: Vec<usize> = s
        .harness
        .state()
        .tests()
        .selected()
        .iter()
        .copied()
        .collect();
    assert_eq!(selected, [2]);
    click(&mut s.harness, RUN_SELECTED);
    wait_until(&mut s.harness, "test done", |app| {
        !app.tests().session().is_running()
    });
    assert_eq!(
        statuses(s.harness.state()),
        [TestStatus::NotRun, TestStatus::NotRun, TestStatus::Pass]
    );
    let names: Vec<String> = s
        .calls
        .lock()
        .unwrap()
        .requests
        .iter()
        .map(|r| r.name.clone())
        .collect();
    assert_eq!(names, ["start up"]);
}

/// C6: Stop during the run: stops at once, later tests do not start.
#[test]
fn stop_during_run() {
    let mut s = setup(Some(&THREE), None);
    // "supply ok" has no end: runs until stopped.
    click(&mut s.harness, RUN_ALL);
    assert!(s.harness.state().tests().session().is_running());
    s.harness.get_by_label("running");
    let start = Instant::now();
    click(&mut s.harness, STOP_TESTS);
    wait_until(&mut s.harness, "stopped", |app| {
        !app.tests().session().is_running()
    });
    assert!(start.elapsed() < Duration::from_secs(3));
    assert_eq!(
        statuses(s.harness.state()),
        [TestStatus::Stopped, TestStatus::NotRun, TestStatus::NotRun]
    );
    s.harness.get_by_label("stopped");
    let calls = s.calls.lock().unwrap();
    assert_eq!(calls.stops, 1);
    assert_eq!(calls.requests.len(), 1);
}

/// C7 (deferred): project CPU limit 2: no `--threads` yet, `lohuwika test`
/// has none (LoHuWiKa#008); the tests still run.
#[test]
fn project_limit_two() {
    let mut s = setup(Some(&THREE), Some("threads = 2"));
    run_three(&mut s);
    let calls = s.calls.lock().unwrap();
    assert_eq!(calls.requests.len(), 3);
    for request in &calls.requests {
        let args = studio_core::test_args(request);
        assert!(!args.iter().any(|a| a == "--threads"));
    }
}

/// C8: no project limit: no `--threads`.
#[test]
fn no_project_limit() {
    let mut s = setup(Some(&THREE), None);
    run_three(&mut s);
    let calls = s.calls.lock().unwrap();
    let args: Vec<String> = studio_core::test_args(&calls.requests[0])
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert!(!args.iter().any(|a| a == "--threads"));
}

/// Closing the project stops its tests and clears the list.
#[test]
fn close_project_stops_tests() {
    let mut s = setup(Some(&THREE), None);
    click(&mut s.harness, RUN_ALL);
    s.harness.get_by_label("File").click();
    settle(&mut s.harness);
    click(&mut s.harness, "Close project");
    wait_until(&mut s.harness, "stopped", |app| {
        !app.tests().session().is_running()
    });
    assert!(s.harness.state().tests().session().rows().is_empty());
    assert_eq!(s.calls.lock().unwrap().stops, 1);
}

#[test]
fn duration_texts() {
    assert_eq!(duration_text(Duration::from_millis(12)), "0.012 s");
    assert_eq!(duration_text(Duration::from_millis(1234)), "1.23 s");
}

// ---- hover text and row colours (studio#039) -----------------------------

/// Steps until `text` is shown; the number of steps. Fails after 10 s.
fn steps_until_shown(harness: &mut Harness<'_, App>, text: &str) -> usize {
    let start = Instant::now();
    let mut steps = 0;
    while harness.query_by_label(text).is_none() {
        assert!(start.elapsed() < Duration::from_secs(10), "no {text:?}");
        harness.step();
        steps += 1;
    }
    steps
}

/// C4 (R3): hover on the failing row: `OPEN_AT_FAILURE`. Hover on a passing
/// row for twice as many frames: no such text.
#[test]
fn failing_row_hover_text() {
    let mut s = setup(Some(&THREE), None);
    run_three(&mut s);
    assert!(s.harness.query_by_label(OPEN_AT_FAILURE).is_none());
    s.harness.get_by_label("output limit").hover();
    let steps = steps_until_shown(&mut s.harness, OPEN_AT_FAILURE);
    s.harness.get_by_label("supply ok").hover();
    for _ in 0..(2 * steps).max(20) {
        s.harness.step();
        assert!(
            s.harness.query_by_label(OPEN_AT_FAILURE).is_none(),
            "hover text on a passing row"
        );
    }
}

/// Colour of the painted status text `status` (first match).
fn status_color(harness: &Harness<'_, App>, status: &str) -> eframe::egui::Color32 {
    fn find(shape: &Shape, status: &str) -> Option<eframe::egui::Color32> {
        match shape {
            Shape::Vec(inner) => inner.iter().find_map(|s| find(s, status)),
            Shape::Text(TextShape { galley, .. }) if galley.text() == status => {
                Some(galley.job.sections.first()?.format.color)
            }
            _ => None,
        }
    }
    harness
        .output()
        .shapes
        .iter()
        .find_map(|c| find(&c.shape, status))
        .unwrap_or_else(|| panic!("{status:?} not painted"))
}

fn visuals(harness: &Harness<'_, App>) -> eframe::egui::Visuals {
    harness.ctx.global_style().visuals.clone()
}

/// C5 (R4): `error` row in the error colour, not in the pass colour.
#[test]
fn error_row_color() {
    let mut s = setup(Some(&THREE), None);
    set_ends(
        &s,
        vec![
            ("supply ok", pass("supply ok")),
            ("output limit", crash(101)),
            ("start up", pass("start up")),
        ],
    );
    click(&mut s.harness, RUN_ALL);
    wait_until(&mut s.harness, "tests done", |app| {
        !app.tests().session().is_running()
    });
    let v = visuals(&s.harness);
    assert_eq!(status_color(&s.harness, "error"), v.error_fg_color);
    assert_eq!(status_color(&s.harness, "pass"), PASS_COLOR);
    assert_ne!(v.error_fg_color, PASS_COLOR);
}

/// C5 (R4): `queued` rows in the normal text colour while a test runs;
/// `stopped` and `not run` weak after Stop.
#[test]
fn queued_and_stopped_row_colors() {
    let mut s = setup(Some(&THREE), None);
    click(&mut s.harness, RUN_ALL);
    assert_eq!(
        statuses(s.harness.state()),
        [TestStatus::Running, TestStatus::Queued, TestStatus::Queued]
    );
    let v = visuals(&s.harness);
    assert_eq!(status_color(&s.harness, "queued"), v.text_color());
    assert_eq!(status_color(&s.harness, "running"), v.text_color());
    click(&mut s.harness, STOP_TESTS);
    wait_until(&mut s.harness, "stopped", |app| {
        !app.tests().session().is_running()
    });
    assert_eq!(status_color(&s.harness, "stopped"), v.weak_text_color());
    assert_eq!(status_color(&s.harness, "not run"), v.weak_text_color());
    assert_ne!(v.weak_text_color(), v.text_color());
}
