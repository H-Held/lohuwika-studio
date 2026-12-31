// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the live edit panel (studio#012). The session is an
//! in-process fake; clock, process and the real program are tested in
//! `studio-core` (`tests/live_edit.rs`).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{
    ADD_SLIDER, App, LIVE_EDIT_BUTTON, LIVE_EDIT_HEADING, NAME_LABEL, NO_PARAMS, PAUSE_LIVE,
    RESUME_LIVE, START_LIVE, STEP_LABEL, STEP_TOO_SMALL, STOP_LIVE,
};
use serde_json::{Value, json};
use studio_core::{
    CaseChecker, CheckOutcome, EditStatus, Error, FolderDialog, LiveEnd, RunEvent, RunHandle,
    RunRequest, Runner, SessionLink,
};

struct FakeDialog(PathBuf);

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        Some(self.0.clone())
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

/// What the fake session got.
#[derive(Default)]
struct Calls {
    asked: Vec<(String, Value)>,
    answers: Vec<String>,
    refuse_set: bool,
    end: Option<LiveEnd>,
    time: f64,
    running: bool,
}

#[derive(Clone, Default)]
struct FakeLink(Arc<Mutex<Calls>>);

impl FakeLink {
    /// Also after a failed check poisoned the mutex: the app stops the
    /// session in `Drop` while a failing test unwinds.
    fn calls(&self) -> MutexGuard<'_, Calls> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SessionLink for FakeLink {
    fn start(&mut self) -> Result<(), Error> {
        let mut calls = self.calls();
        calls.running = true;
        calls.time = 0.0;
        Ok(())
    }

    fn send(&mut self, line: &str) {
        let ask: Value = serde_json::from_str(line).unwrap();
        let mut calls = self.calls();
        let method = ask["method"].as_str().unwrap().to_string();
        let params = ask["params"].clone();
        let result = match method.as_str() {
            "load" => json!({"time": 0.0, "signals": ["v(a)", "i(v1)"], "warnings": []}),
            "advance" => {
                calls.time = params["until"].as_f64().unwrap();
                json!({"time": calls.time, "done": true, "notices": []})
            }
            "get" => {
                let time = [params["from"].as_f64().unwrap(), calls.time];
                json!({"time": time, "signals": {"v(a)": time, "i(v1)": time}})
            }
            _ => json!({"time": calls.time}),
        };
        let mut answer = json!({"jsonrpc": "2.0", "id": ask["id"], "result": result});
        if method == "set_param" && calls.refuse_set {
            let error = json!({"code": -32003, "message": "E1112: R1.r must be > 0"});
            answer = json!({"jsonrpc": "2.0", "id": ask["id"], "error": error});
        }
        calls.asked.push((method, params));
        calls.answers.push(answer.to_string());
    }

    fn lines(&mut self) -> Vec<String> {
        std::mem::take(&mut self.calls().answers)
    }

    fn poll(&mut self) -> Option<LiveEnd> {
        self.calls().end.take()
    }

    fn stop(&mut self) {
        self.calls().running = false;
    }
}

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    link: FakeLink,
}

/// Project with the case `a.cir` (V1 = 5, R1 = 1k) and `b.cir` (nothing to
/// change), `a.cir` selected, live edit panel open.
fn setup() -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let link = FakeLink::default();
    let app = App::new(
        Box::new(FakeDialog(parent.path().to_path_buf())),
        None,
        None,
        Box::new(NoRunner),
    )
    .with_case_checker(Arc::new(NoCheck))
    .with_session_link(Box::new(link.clone()));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.run();
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Live");
    harness.run();
    click(&mut harness, "Create");
    let cases = parent.path().join("Live").join("cases");
    fs::write(cases.join("a.cir"), "a\nV1 a 0 5\nR1 a 0 1k\n.end\n").unwrap();
    fs::write(cases.join("b.cir"), "b\n.end\n").unwrap();
    settle(&mut harness);
    click(&mut harness, LIVE_EDIT_BUTTON);
    assert!(harness.query_by_label(LIVE_EDIT_HEADING).is_some());
    let start = harness.get_by_role_and_label(Role::Button, START_LIVE);
    assert!(start.accesskit_node().is_disabled(), "no case selected");
    harness.get_by_label("a.cir").click();
    settle(&mut harness);
    Setup {
        _parent: parent,
        harness,
        link,
    }
}

fn settle(harness: &mut Harness<'_, App>) {
    harness.run_steps(8);
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    settle(harness);
}

impl Setup {
    fn status(&self) -> EditStatus {
        self.harness.state().live_edit().session().status().clone()
    }

    fn asked(&self, method: &str) -> Vec<Value> {
        let calls = self.link.calls();
        let of = calls.asked.iter().filter(|(m, _)| m == method);
        of.map(|(_, params)| params.clone()).collect()
    }

    fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(start.elapsed() < Duration::from_secs(10), "{what}");
            self.harness.step();
        }
    }

    fn has(&self, text: &str) -> bool {
        self.harness.query_by_label(text).is_some()
    }

    fn disabled(&self, button: &str) -> bool {
        let node = self.harness.get_by_role_and_label(Role::Button, button);
        node.accesskit_node().is_disabled()
    }

    fn mouse(&mut self, pos: Pos2, pressed: Option<bool>) {
        self.harness.event(Event::PointerMoved(pos));
        if let Some(pressed) = pressed {
            self.harness.event(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        self.harness.step();
    }
}

/// C1 (R1), C4 (R4): Start loads the selected case and the curve grows in
/// the waveform viewer; Stop ends the session, the curve stays.
#[test]
fn start_draws_the_curve_and_stop_ends_it() {
    let mut setup = setup();
    assert!(setup.disabled(PAUSE_LIVE) && setup.disabled(STOP_LIVE));
    click(&mut setup.harness, START_LIVE);
    setup.until("samples", |s| {
        let wave = s.harness.state().waveform().waveform();
        wave.is_some_and(|w| w.time.len() > 3)
    });
    let netlist = setup.asked("load")[0]["netlist"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(Path::new(&netlist).ends_with("cases/a.cir"), "{netlist}");
    let panel = setup.harness.state().waveform();
    let name = panel.file().unwrap().file_name().unwrap();
    assert_eq!(name, "a.cir (live)");
    assert_eq!(panel.shown(), [true, false]);
    assert!(setup.disabled(START_LIVE));
    click(&mut setup.harness, STOP_LIVE);
    assert_eq!(setup.status(), EditStatus::Stopped);
    assert!(!setup.link.calls().running);
    let wave = setup.harness.state().waveform().waveform().unwrap();
    assert!(wave.time.len() > 3);
    assert!(!setup.disabled(START_LIVE));
}

/// C2 (R2): the slider moves with the mouse; one `set_param` when it is
/// released.
#[test]
fn released_slider_sends_one_value() {
    let mut setup = setup();
    click(&mut setup.harness, ADD_SLIDER);
    click(&mut setup.harness, "R1 r = 1000");
    click(&mut setup.harness, START_LIVE);
    setup.until("running", |s| s.status() == EditStatus::Running);
    let slider = setup.harness.get_by_role_and_label(Role::Slider, "R1 r");
    let rect = slider.rect();
    let at = |part: f32| Pos2::new(rect.left() + rect.width() * part, rect.center().y);
    setup.mouse(at(0.5), Some(true));
    for part in [0.55, 0.6, 0.65] {
        setup.mouse(at(part), None);
    }
    let shown = setup.harness.state().live_edit().session().sliders()[0].shown;
    assert!(shown > 1100.0 && shown < 10_000.0, "{shown}");
    assert_eq!(setup.asked("set_param").len(), 0, "still held");
    setup.mouse(at(0.65), Some(false));
    settle(&mut setup.harness);
    let sent = setup.asked("set_param");
    assert_eq!(sent.len(), 1);
    assert_eq!(
        (&sent[0]["element"], &sent[0]["key"]),
        (&"R1".into(), &"r".into())
    );
    let slider = setup.harness.state().live_edit().session().sliders()[0].clone();
    let value = sent[0]["value"].as_f64().unwrap();
    assert!((value / slider.value - 1.0).abs() < 1e-12, "{value}");
    assert!(slider.value > 1100.0);
}

/// C5 (R2): a refused value: STU110, paused, the slider goes back; Resume
/// goes on.
#[test]
fn refused_value_shows_stu110() {
    let mut setup = setup();
    click(&mut setup.harness, ADD_SLIDER);
    click(&mut setup.harness, "R1 r = 1000");
    click(&mut setup.harness, START_LIVE);
    setup.until("running", |s| s.status() == EditStatus::Running);
    setup.link.calls().refuse_set = true;
    let slider = setup.harness.get_by_role_and_label(Role::Slider, "R1 r");
    let pos = slider.rect().right_center() - Vec2::new(8.0, 0.0);
    setup.mouse(pos, Some(true));
    setup.mouse(pos, Some(false));
    setup.until("paused", |s| s.status() == EditStatus::Paused);
    settle(&mut setup.harness);
    assert!(setup.has("error STU110: live session error: E1112: R1.r must be > 0"));
    let slider = setup.harness.state().live_edit().session().sliders()[0].clone();
    assert_eq!((slider.shown, slider.value), (1000.0, 1000.0));
    click(&mut setup.harness, RESUME_LIVE);
    assert_eq!(setup.status(), EditStatus::Running);
    assert!(setup.harness.query_by_label_contains("STU110").is_none());
}

/// C7 (R4): the session ends by itself.
#[test]
fn ended_session_shows_stu111() {
    let mut setup = setup();
    click(&mut setup.harness, START_LIVE);
    setup.link.calls().end = Some(LiveEnd {
        exit_code: Some(1),
        stderr: "some reason\n".to_string(),
    });
    setup.until("ended", |s| s.status() == EditStatus::Failed);
    settle(&mut setup.harness);
    assert!(setup.has("error STU111: live session ended (exit 1)"));
    assert!(setup.has("some reason"));
    assert!(!setup.disabled(START_LIVE));
}

/// C8 (R1): step 0 is refused with the smallest value, Start is disabled;
/// 1 is taken.
#[test]
fn step_0_is_refused() {
    let mut setup = setup();
    let type_step = |setup: &mut Setup, text: &str| {
        let field = setup
            .harness
            .get_by_role_and_label(Role::TextInput, STEP_LABEL);
        field.focus();
        setup.harness.step();
        for _ in 0..4 {
            setup.harness.key_press(eframe::egui::Key::Backspace);
            setup.harness.key_press(eframe::egui::Key::Delete);
        }
        let field = setup
            .harness
            .get_by_role_and_label(Role::TextInput, STEP_LABEL);
        field.type_text(text);
        settle(&mut setup.harness);
    };
    type_step(&mut setup, "0");
    assert!(setup.has(STEP_TOO_SMALL));
    assert!(setup.disabled(START_LIVE));
    type_step(&mut setup, "1");
    assert!(!setup.has(STEP_TOO_SMALL));
    assert!(!setup.disabled(START_LIVE));
    let step = setup.harness.state().live_edit().session().step();
    assert_eq!(step.to_bits(), 0.001f64.to_bits());
}

/// Another case ends the run and takes its sliders away; a case without
/// changeable values says so.
#[test]
fn other_case_ends_the_run() {
    let mut setup = setup();
    click(&mut setup.harness, ADD_SLIDER);
    click(&mut setup.harness, "V1 dc = 5");
    click(&mut setup.harness, START_LIVE);
    setup.until("running", |s| s.status() == EditStatus::Running);
    setup.harness.get_by_label("b.cir").click();
    settle(&mut setup.harness);
    assert_eq!(setup.status(), EditStatus::Stopped);
    assert!(!setup.link.calls().running);
    assert!(setup.has(NO_PARAMS));
    assert_eq!(setup.harness.state().live_edit().session().sliders(), []);
}

/// studio#063: the netlist changed after the slider was added: slider and run
/// have the same value; a slider without its element goes.
#[test]
fn start_reads_a_changed_netlist() {
    let mut setup = setup();
    let case = setup._parent.path().join("Live/cases/a.cir");
    for slider in ["R1 r = 1000", "V1 dc = 5"] {
        click(&mut setup.harness, ADD_SLIDER);
        click(&mut setup.harness, slider);
    }
    fs::write(&case, "a\nI1 a 0 5\nR1 a 0 2k\n.end\n").unwrap();
    click(&mut setup.harness, START_LIVE);
    setup.until("running", |s| s.status() == EditStatus::Running);
    assert_eq!(setup.asked("set_param").len(), 0);
    let sliders = setup.harness.state().live_edit().session().sliders();
    assert_eq!(sliders.len(), 1, "{sliders:?}");
    assert_eq!((sliders[0].value, sliders[0].shown), (2000.0, 2000.0));
}

/// studio#063: a netlist that cannot be read takes no slider away.
#[test]
fn unreadable_netlist_keeps_the_sliders() {
    let mut setup = setup();
    click(&mut setup.harness, ADD_SLIDER);
    click(&mut setup.harness, "R1 r = 1000");
    let before = setup
        .harness
        .state()
        .live_edit()
        .session()
        .sliders()
        .to_vec();
    fs::remove_file(setup._parent.path().join("Live/cases/a.cir")).unwrap();
    // Without a new frame before: the case list would drop the case.
    setup
        .harness
        .get_by_role_and_label(Role::Button, START_LIVE)
        .click();
    setup.harness.step();
    let session = setup.harness.state().live_edit().session();
    assert_ne!(session.status(), &EditStatus::Idle, "not started");
    assert_eq!(session.sliders(), before);
}

mod speed_medium {
    use super::*;

    /// C9 (R3): 2 s of pause without an `advance`.
    #[test]
    fn pause_sends_nothing_for_2_s() {
        let mut setup = setup();
        click(&mut setup.harness, START_LIVE);
        setup.until("steps", |s| s.asked("advance").len() > 2);
        click(&mut setup.harness, PAUSE_LIVE);
        assert_eq!(setup.status(), EditStatus::Paused);
        let sent = setup.asked("advance").len();
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            setup.harness.step();
        }
        assert_eq!(setup.asked("advance").len(), sent);
        click(&mut setup.harness, RESUME_LIVE);
        setup.until("goes on", |s| s.asked("advance").len() > sent);
    }
}
