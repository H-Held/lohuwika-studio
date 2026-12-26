// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the check results (studio#014). Reports are real
//! `lohuwika run --report json` output in `studio-core/tests/data/reports/`.

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::accesskit::Role;
use eframe::egui::{Vec2, Visuals};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use lohuwika_studio::{
    App, CHECKS_HEADING, CURSOR_LABELS, NAME_LABEL, NO_TIME, NO_TIME_REPORT, PASS_COLOR, UNDEFINED,
    WaveformPanel, short_value, verdict_color,
};
use studio_core::{
    CaseChecker, CheckOutcome, Error, FolderDialog, RunEvent, RunHandle, RunRequest, Runner,
    Verdict,
};

struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

/// The test sets the end state and the report the runner names.
#[derive(Default)]
struct Calls {
    end: Option<RunEvent>,
    report: Option<PathBuf>,
    active: bool,
}

struct FakeRunner {
    calls: Arc<Mutex<Calls>>,
    last: RunEvent,
}

impl Runner for FakeRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let mut calls = self.calls.lock().unwrap();
        calls.active = true;
        calls.end = None;
        self.last = RunEvent::Running;
        Ok(RunHandle {
            result: request.results_dir.join("fake.csv"),
            case: request.case,
        })
    }

    fn stop(&mut self) {}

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

    fn report(&self) -> Option<PathBuf> {
        let calls = self.calls.lock().unwrap();
        matches!(self.last, RunEvent::Finished { .. })
            .then(|| calls.report.clone())
            .flatten()
    }
}

/// No `lohuwika check`; answers at once.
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

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../studio-core/tests/data/reports")
        .join(name)
}

const RESULT: &str = "rc-20261214T120000Z.csv";
const REPORT: &str = "rc-20261214T120000Z.json";

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
    results: PathBuf,
}

/// Project "Chk" with case `rc.cir` = `pass.cir`; Run clicked, still running.
fn setup() -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(FakeRunner {
            calls: Arc::clone(&calls),
            last: RunEvent::Idle,
        }),
    )
    .with_case_checker(Arc::new(NoCheck));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.run();
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Chk");
    harness.run();
    click(&mut harness, "Create");
    let project = parent.path().join("Chk");
    fs::copy(data("pass.cir"), project.join("cases").join("rc.cir")).unwrap();
    harness.run();
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    Setup {
        _parent: parent,
        harness,
        calls,
        results: project.join("results"),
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
    harness.run();
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run();
}

/// Ends the run with the result CSV and `report` (copied from `source`, or
/// missing for `None`) as the report the runner names.
fn finish(s: &mut Setup, source: Option<&str>) -> PathBuf {
    finish_with(s, "rc.csv", source)
}

/// As [`finish`], with the result CSV copied from `csv`.
fn finish_with(s: &mut Setup, csv: &str, source: Option<&str>) -> PathBuf {
    let result = s.results.join(RESULT);
    fs::copy(data(csv), &result).unwrap();
    let report = s.results.join(REPORT);
    if let Some(source) = source {
        fs::copy(data(source), &report).unwrap();
    }
    {
        let mut calls = s.calls.lock().unwrap();
        calls.report = Some(report.clone());
        calls.end = Some(RunEvent::Finished { result });
    }
    wait_until(&mut s.harness, "report loaded", |app| {
        app.checks().report().is_some() || app.checks().error().is_some()
    });
    report
}

fn cursor(harness: &Harness<'_, App>) -> Option<f64> {
    harness.state().waveform().view().unwrap().cursor(0)
}

fn has_label(harness: &Harness<'_, App>, label: &str) -> bool {
    harness.query_by_label(label).is_some()
}

/// C1: passing report: pane with all rows; PASS in green.
#[test]
fn pass_report_lists_rows() {
    let mut s = setup();
    finish(&mut s, Some("pass.json"));
    let h = &s.harness;
    h.get_by_label(CHECKS_HEADING);
    for head in ["name", "value", "unit", "min", "max", "result"] {
        h.get_by_label(head);
    }
    for text in [
        "vmax",
        "vmid",
        "rise",
        "4.99938",
        "4.32333",
        "0.0021972",
        "4.9",
        "5.1",
    ] {
        h.get_by_label(text);
    }
    assert_eq!(h.query_all_by_label("PASS").count(), 1);
    assert_eq!(h.query_all_by_label("FAIL").count(), 0);
    assert_eq!(h.query_all_by_label("V").count(), 2);
    h.get_by_label("s");
    let visuals = Visuals::light();
    assert_eq!(verdict_color(Verdict::Pass, &visuals), PASS_COLOR);
    assert_eq!(PASS_COLOR.g(), 150);
    assert!(PASS_COLOR.g() > PASS_COLOR.r() && PASS_COLOR.g() > PASS_COLOR.b());
    // Curves stay.
    assert!(h.state().waveform().waveform().is_some());
}

/// C8: status bar of a passing report.
#[test]
fn pass_report_status() {
    let mut s = setup();
    finish(&mut s, Some("pass.json"));
    s.harness.get_by_label("1/1 checks passed");
    s.harness.get_by_label(&format!("Finished: {RESULT}"));
}

/// C2, C4: failing report (exit 3 = Finished): FAIL red, `0/1 checks passed`.
#[test]
fn fail_report_red_and_status() {
    let mut s = setup();
    finish(&mut s, Some("fail.json"));
    let h = &s.harness;
    h.get_by_label(&format!("Finished: {RESULT}"));
    h.get_by_label("0/1 checks passed");
    assert_eq!(h.query_all_by_label("FAIL").count(), 1);
    assert_eq!(h.query_all_by_label("PASS").count(), 0);
    h.get_by_label("error E1001: 1 of 1 checks failed");
    for visuals in [Visuals::light(), Visuals::dark()] {
        let red = verdict_color(Verdict::Fail, &visuals);
        assert_eq!(red, visuals.error_fg_color);
        assert_ne!(red, PASS_COLOR);
    }
    assert!(h.state().waveform().waveform().is_some());
}

/// C5: failed run: no pane, no status, state `Failed`.
#[test]
fn failed_run_shows_no_checks() {
    let mut s = setup();
    s.calls.lock().unwrap().end = Some(RunEvent::Failed {
        error: Error::RunFailed {
            line: "boom".to_string(),
        },
    });
    s.harness.run();
    s.harness
        .get_by_label("Failed: error STU031: simulation failed: boom");
    assert!(!has_label(&s.harness, CHECKS_HEADING));
    assert!(s.harness.query_by_label_contains("checks passed").is_none());
}

/// C3: click on a `find at=` measurement moves cursor 1 there.
#[test]
fn click_find_moves_cursor() {
    let mut s = setup();
    finish(&mut s, Some("pass.json"));
    assert_eq!(cursor(&s.harness), None);
    s.harness.get_by_label("vmid").click();
    s.harness.run();
    assert_eq!(cursor(&s.harness), Some(3e-3));
    let field = s
        .harness
        .get_by_role_and_label(Role::TextInput, CURSOR_LABELS[0]);
    assert_eq!(field.value().as_deref(), Some("0.003"));
}

/// C9: click on `max` (and on `trig/targ`, no time in report 1.0) keeps the cursor.
#[test]
fn click_without_time_keeps_cursor() {
    let mut s = setup();
    finish(&mut s, Some("pass.json"));
    s.harness.get_by_label("vmax").click();
    s.harness.run();
    assert_eq!(cursor(&s.harness), None);
    s.harness.get_by_label("vmid").click();
    s.harness.run();
    for name in ["vmax", "rise"] {
        s.harness.get_by_label(name).click();
        s.harness.run();
        assert_eq!(cursor(&s.harness), Some(3e-3), "{name}");
    }
}

/// C6: report missing after the run: STU120, curves still shown.
#[test]
fn missing_report_stu120_curves_shown() {
    let mut s = setup();
    let report = finish(&mut s, None);
    let reason = fs::read(&report).unwrap_err().to_string();
    s.harness.get_by_label(&format!(
        "error STU120: check report {} cannot be read: {reason}",
        report.display()
    ));
    assert!(s.harness.state().waveform().waveform().is_some());
    assert!(s.harness.state().waveform().plot_rect().is_some());
    assert!(s.harness.query_by_label_contains("checks passed").is_none());
}

/// C7: report version 2.0: STU121, curves still shown.
#[test]
fn version_2_stu121() {
    let mut s = setup();
    let text = fs::read_to_string(data("pass.json"))
        .unwrap()
        .replace("\"1.0\"", "\"2.0\"");
    let report = s.results.join(REPORT);
    fs::write(&report, text).unwrap();
    fs::copy(data("rc.csv"), s.results.join(RESULT)).unwrap();
    {
        let mut calls = s.calls.lock().unwrap();
        calls.report = Some(report);
        calls.end = Some(RunEvent::Finished {
            result: s.results.join(RESULT),
        });
    }
    wait_until(&mut s.harness, "report error", |app| {
        app.checks().error().is_some()
    });
    s.harness
        .get_by_label("error STU121: check report version 2.0 not supported");
    assert!(!has_label(&s.harness, "vmax"));
    assert!(s.harness.state().waveform().waveform().is_some());
}

/// Result list: a result with `<stem>.json` shows its checks, one without
/// shows none.
#[test]
fn result_list_follows_report() {
    let mut s = setup();
    finish(&mut s, Some("fail.json"));
    let older = "rc-20261213T120000Z.csv";
    fs::copy(data("rc.csv"), s.results.join(older)).unwrap();
    s.harness.run();
    s.harness.get_by_label(older).click();
    s.harness.run();
    assert!(s.harness.state().checks().report().is_none());
    assert!(!has_label(&s.harness, CHECKS_HEADING));
    assert!(s.harness.query_by_label_contains("checks passed").is_none());
    s.harness.get_by_label(RESULT).click();
    s.harness.run();
    s.harness.get_by_label("0/1 checks passed");
    s.harness.get_by_label(CHECKS_HEADING);
}

/// Undefined value and 6 digits as the `lohuwika run` table.
#[test]
fn value_texts() {
    assert_eq!(short_value(None), UNDEFINED);
    assert_eq!(short_value(Some(4.999_382_996_903_921)), "4.99938");
    assert_eq!(short_value(Some(0.002_197_203_592_989_851_7)), "0.0021972");
    assert_eq!(short_value(Some(0.0)), "0");
}

// ---- report 1.1: cursor to `time` (studio#031) ---------------------------
// `ramp.json`: real report 1.1 (LoHuWiKa#142) of `ramp.cir`, CSV `ramp.csv`.

/// Clicks the name `name` of a row.
fn click_row(harness: &mut Harness<'_, App>, name: &str) {
    harness.get_by_label(name).click();
    harness.run();
}

/// Hover text of row `name` is shown.
fn hover_text(harness: &mut Harness<'_, App>, name: &str, text: &str) {
    harness.get_by_label(name).hover();
    harness.run();
    let start = Instant::now();
    while harness.query_by_label(text).is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "no hover text on {name}"
        );
        harness.step();
    }
}

/// C1: trig/targ row with time 1.5 ms: cursor 1 at 1.5 ms.
#[test]
fn click_trig_targ_moves_cursor_1_1() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    assert_eq!(cursor(&s.harness), None);
    click_row(&mut s.harness, "rise");
    assert_eq!(cursor(&s.harness), Some(0.0015));
    let field = s
        .harness
        .get_by_role_and_label(Role::TextInput, CURSOR_LABELS[0]);
    assert_eq!(field.value().as_deref(), Some("0.0015"));
}

/// C2: max and min rows with time: cursor there; find too.
#[test]
fn click_max_min_find_moves_cursor_1_1() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    for (name, t) in [("vmax", 0.002), ("vlow", 0.0012), ("vmid", 0.003)] {
        click_row(&mut s.harness, name);
        assert_eq!(cursor(&s.harness), Some(t), "{name}");
    }
}

/// C3: avg row (`time` null) and undefined row: cursor unchanged, hover text.
#[test]
fn click_null_time_keeps_cursor_1_1() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    click_row(&mut s.harness, "vavg");
    assert_eq!(cursor(&s.harness), None);
    click_row(&mut s.harness, "rise");
    for name in ["vavg", "never"] {
        click_row(&mut s.harness, name);
        assert_eq!(cursor(&s.harness), Some(0.0015), "{name}");
    }
    hover_text(&mut s.harness, "vavg", NO_TIME_REPORT);
    assert!(s.harness.query_by_label(NO_TIME).is_none());
}

/// R3: with 1.1 the netlist `at=` is not read. Case `rc.cir` has `vmid find
/// at=3m`; the report says `time` null: no cursor.
#[test]
fn report_1_1_ignores_netlist_at() {
    let mut s = setup();
    let text = fs::read_to_string(data("pass.json"))
        .unwrap()
        .replace("\"1.0\"", "\"1.1\"")
        .replace("\"name\"", "\"time\": null,\n      \"name\"");
    // Absolute path: `data` joins it as is.
    let source = s.results.parent().unwrap().join("null-times.json");
    fs::write(&source, text).unwrap();
    finish(&mut s, Some(source.to_str().unwrap()));
    assert!(s.harness.state().checks().report().unwrap().has_times());
    assert_eq!(s.harness.state().checks().time_of("vmid"), None);
    click_row(&mut s.harness, "vmid");
    assert_eq!(cursor(&s.harness), None);
}

/// C4: report 1.0 hover text of a row without time stays the 014 text.
#[test]
fn report_1_0_hover_text() {
    let mut s = setup();
    finish(&mut s, Some("pass.json"));
    assert_eq!(s.harness.state().checks().time_of("vmid"), Some(3e-3));
    hover_text(&mut s.harness, "vmax", NO_TIME);
    assert!(s.harness.query_by_label(NO_TIME_REPORT).is_none());
}

// ---- time outside the zoomed view (studio#038) ---------------------------
// `ramp.csv` runs from 0 to 4 ms.

fn range(harness: &Harness<'_, App>) -> (f64, f64) {
    harness.state().waveform().view().unwrap().range()
}

/// Zooms the waveform view to `a..b` and draws a frame.
fn zoom(harness: &mut Harness<'_, App>, a: f64, b: f64) {
    let view = harness.state_mut().waveform_mut().view_mut().unwrap();
    assert!(view.zoom_box(a, b));
    harness.run();
}

/// C1: view on the first 10 % (0 to 0.4 ms), click on `vmid` at 3 ms (75 %):
/// the view moves to show 3 ms, same span, cursor 1 at 3 ms.
#[test]
fn click_outside_view_moves_view_038() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    zoom(&mut s.harness, 0.0, 0.0004);
    click_row(&mut s.harness, "vmid");
    assert_eq!(cursor(&s.harness), Some(0.003));
    let (start, end) = range(&s.harness);
    assert!(start <= 0.003 && 0.003 <= end, "range {start}..{end}");
    assert!(
        ((end - start) - 0.0004).abs() < 1e-12,
        "span {start}..{end}"
    );
}

/// C1, at the end of the run: the view stays inside the full range.
#[test]
fn click_near_end_keeps_view_inside_038() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    zoom(&mut s.harness, 0.0, 0.002);
    click_row(&mut s.harness, "vmid");
    assert_eq!(cursor(&s.harness), Some(0.003));
    assert_eq!(range(&s.harness), (0.002, 0.004));
}

/// C2: time inside the shown range: range unchanged, cursor 1 at the time.
#[test]
fn click_inside_view_keeps_range_038() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    zoom(&mut s.harness, 0.001, 0.0018);
    click_row(&mut s.harness, "rise");
    assert_eq!(cursor(&s.harness), Some(0.0015));
    assert_eq!(range(&s.harness), (0.001, 0.0018));
}

/// C3: measurement without a time: range and cursors unchanged.
#[test]
fn click_without_time_keeps_range_038() {
    let mut s = setup();
    finish_with(&mut s, "ramp.csv", Some("ramp.json"));
    zoom(&mut s.harness, 0.0, 0.0004);
    for name in ["vavg", "never"] {
        click_row(&mut s.harness, name);
        assert_eq!(cursor(&s.harness), None, "{name}");
        assert_eq!(range(&s.harness), (0.0, 0.0004), "{name}");
    }
    hover_text(&mut s.harness, "vavg", NO_TIME_REPORT);
}

/// `WaveformPanel` with `ramp.csv`, zoomed to `a..b`; no window.
fn ramp_panel(a: f64, b: f64) -> WaveformPanel {
    let mut panel = WaveformPanel::default();
    panel.open(&data("ramp.csv"));
    assert!(panel.view_mut().unwrap().zoom_box(a, b));
    panel
}

/// R1 without a window: time before the view moves it back, centred on the
/// time as far as the full range allows; same span.
#[test]
fn cursor_to_outside_pans_038() {
    let mut panel = ramp_panel(0.003, 0.0034);
    panel.cursor_to(0.0015);
    let view = panel.view().unwrap();
    assert_eq!(view.cursor(0), Some(0.0015));
    let (start, end) = view.range();
    assert!((start - 0.0013).abs() < 1e-12 && (end - 0.0017).abs() < 1e-12);
    let mut panel = ramp_panel(0.003, 0.0034);
    panel.cursor_to(0.0);
    let (start, end) = panel.view().unwrap().range();
    // Span 0.0034 - 0.003 is 0.4 ms only up to rounding.
    assert!(
        start == 0.0 && (end - 0.0004).abs() < 1e-12,
        "{start}..{end}"
    );
}

/// Negative without a window: a time that is not finite changes neither
/// range nor cursors; without a result nothing happens.
#[test]
fn cursor_to_not_finite_changes_nothing_038() {
    let mut panel = ramp_panel(0.001, 0.0014);
    panel.cursor_to(0.001);
    let before = panel.view().unwrap().clone();
    for t in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        panel.cursor_to(t);
        assert_eq!(panel.view(), Some(&before), "{t}");
    }
    let mut empty = WaveformPanel::default();
    empty.cursor_to(0.001);
    assert!(empty.view().is_none());
}

/// studio#039 R4: `-` (no limit) in the weak text colour, neither PASS green
/// nor the error colour, in light and dark.
#[test]
fn unchecked_verdict_color_weak_039() {
    for visuals in [Visuals::light(), Visuals::dark()] {
        let weak = verdict_color(Verdict::Unchecked, &visuals);
        assert_eq!(weak, visuals.weak_text_color());
        assert_ne!(weak, PASS_COLOR);
        assert_ne!(weak, visuals.error_fg_color);
        assert_ne!(weak, verdict_color(Verdict::Pass, &visuals));
    }
}
