// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the live Monte Carlo panel (studio#022). The engine is an
//! in-process fake that hands out the lines of a recorded real stream;
//! process and TCP handling are tested in `studio-core` (`tests/live.rs`).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use cpu_time::ThreadTime;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{
    App, LAYOUT_HEADING, LIVE_BUTTON, LIVE_HEADING, MAX_CHANGES, NAME_LABEL, NEW_MARK, NO_CHANGES,
    SELECT_CASE, START_MC, STOP_STREAM, STREAM_RUNNING, WORST_HEADING, start_hover_text,
};
use studio_core::{
    CaseChecker, CheckOutcome, Compat, CompatCheck, EmuInfo, EngineInfo, Error, FolderDialog,
    LiveEnd, LiveEngine, LiveJob, LiveLine, NO_RUNS, Probe, Prober, RunEvent, RunHandle,
    RunRequest, Runner, Version, parse_live_line, stats_line, worst_line,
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

/// What the fake engine got and gives.
#[derive(Default)]
struct Calls {
    /// Lines the next `lines(Analysis)` gives.
    lines: Vec<String>,
    /// End of the analysis, once set.
    end: Option<LiveEnd>,
    started: Vec<(LiveJob, Vec<OsString>)>,
    running: Vec<LiveJob>,
}

struct FakeEngine(Arc<Mutex<Calls>>);

impl FakeEngine {
    /// The calls, also after a failed check poisoned the mutex. The app ends
    /// the stream in `Drop` while a failing test unwinds; a second panic
    /// there would abort the whole test binary (TC-045-1).
    fn calls(&self) -> MutexGuard<'_, Calls> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl LiveEngine for FakeEngine {
    fn start(&mut self, job: LiveJob, args: &[OsString]) -> Result<(), Error> {
        let mut calls = self.calls();
        if job == LiveJob::Rerun {
            // `-o <dir>/` and `--mc <run>`: the file of the run.
            let at = args.iter().position(|a| a == "-o").unwrap();
            let run = args[2].to_string_lossy().into_owned();
            let file = PathBuf::from(&args[at + 1]).join(format!("{run}.csv"));
            fs::write(file, format!("time,v(a)\n0,0\n1e-06,{run}\n")).unwrap();
        }
        calls.started.push((job, args.to_vec()));
        calls.running.push(job);
        Ok(())
    }

    fn stop(&mut self, job: LiveJob) {
        self.calls().running.retain(|j| *j != job);
    }

    fn lines(&mut self, job: LiveJob) -> Vec<String> {
        if job == LiveJob::Analysis {
            return std::mem::take(&mut self.calls().lines);
        }
        Vec::new()
    }

    fn poll(&mut self, job: LiveJob) -> Option<LiveEnd> {
        let mut calls = self.calls();
        if !calls.running.contains(&job) {
            return None;
        }
        let end = match job {
            LiveJob::Analysis => calls.end.take()?,
            LiveJob::Rerun => LiveEnd {
                exit_code: Some(0),
                stderr: String::new(),
            },
        };
        calls.running.retain(|j| *j != job);
        Some(end)
    }
}

fn recorded() -> Vec<String> {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../studio-core/tests/data/live/mc200.jsonl");
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
    project: PathBuf,
}

/// Project "Live" with case `a.cir` selected, live panel open.
fn setup() -> Setup {
    setup_with(None)
}

/// As [`setup`]; with `compat`, the version check of `compat` (its dialog
/// closed).
fn setup_with(compat: Option<CompatCheck>) -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let mut app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(NoRunner),
    )
    .with_case_checker(Arc::new(NoCheck))
    .with_live_engine(Box::new(FakeEngine(Arc::clone(&calls))));
    let dialog = compat.is_some();
    if let Some(compat) = compat {
        app = app.with_compat_check(compat);
    }
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.run();
    if dialog {
        click(&mut harness, "Close");
    }
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Live");
    harness.run();
    click(&mut harness, "Create");
    let project = parent.path().join("Live");
    fs::write(project.join("cases/a.cir"), "* a\n").unwrap();
    settle(&mut harness);
    harness.get_by_label("a.cir").click();
    settle(&mut harness);
    click(&mut harness, LIVE_BUTTON);
    assert!(harness.query_by_label(LIVE_HEADING).is_some());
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

/// Hands out `lines`, ends the analysis with `code`, and waits until the
/// panel shows the end (the update limit holds the last lines up to 100 ms).
fn stream(setup: &mut Setup, lines: Vec<String>, code: i32, stderr: &str) {
    {
        let mut calls = setup.calls.lock().unwrap();
        calls.lines = lines;
        calls.end = Some(LiveEnd {
            exit_code: Some(code),
            stderr: stderr.to_string(),
        });
    }
    let start = Instant::now();
    while setup.harness.state().live().session().is_running() {
        assert!(start.elapsed() < Duration::from_secs(10), "no end");
        setup.harness.step();
    }
    settle(&mut setup.harness);
}

fn has_label(harness: &Harness<'_, App>, text: &str) -> bool {
    harness.query_by_label(text).is_some()
}

fn last_stats() -> studio_core::McStats {
    match parse_live_line(recorded().last().unwrap()).unwrap().line {
        LiveLine::Stats(stats) => stats,
        other => panic!("not stats: {other:?}"),
    }
}

/// C1 (R1, R2): Start runs `--mc <n> --live stdout` of the selected case;
/// the panel shows statistics, yield and the worst runs of the last
/// `mc_stats`.
#[test]
fn start_shows_stats_yield_and_worst_runs() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    {
        let calls = setup.calls.lock().unwrap();
        let (job, args) = &calls.started[0];
        assert_eq!(*job, LiveJob::Analysis);
        // TC-045-1: joined part by part, as Studio builds the case path
        // (`cases(&dir.join("cases"))`); `join("cases/a.cir")` kept the `/`
        // on Windows, and `OsString` compares bytes.
        let case = setup.project.join("cases").join("a.cir");
        let expected: Vec<OsString> = ["run", "--mc", "1000", "--live", "stdout"]
            .iter()
            .map(OsString::from)
            .chain([case.into_os_string()])
            .collect();
        assert_eq!(args, &expected);
    }
    stream(&mut setup, recorded(), 3, "error E1001: yield 128/200\n");
    let harness = &setup.harness;
    assert!(has_label(harness, "Finished: 200 of 200 runs"));
    let stats = last_stats();
    for meas in &stats.meas {
        let line = format!("{}: {}", meas.name, stats_line(meas));
        assert!(has_label(harness, &line), "{line}");
    }
    let part = stats.yield_part.unwrap();
    assert!(
        harness
            .query_by_label_contains(&format!("Yield {:.1} %", part * 100.0))
            .is_some()
    );
    assert!(has_label(harness, WORST_HEADING));
    for worst in &stats.worst {
        let text = worst_line(worst);
        let button = harness.get_by_role_and_label(Role::Button, &text);
        assert!(!button.accesskit_node().is_disabled());
    }
    assert_eq!(stats.worst.len(), 10);
}

/// C2 (R1): `live_version` 2: STU221, nothing shown.
#[test]
fn version_2_shows_stu221_and_nothing_else() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    let mut lines = recorded();
    lines[0] = r#"{"kind":"hello","live_version":2}"#.to_string();
    stream(&mut setup, lines, 3, "");
    let harness = &setup.harness;
    assert!(has_label(
        harness,
        "error STU221: live stream version 2 not supported (need 1)"
    ));
    assert!(!has_label(harness, WORST_HEADING));
    assert!(harness.query_by_label_contains("Yield").is_none());
    assert!(harness.query_by_label_contains("vend:").is_none());
}

/// C3 (R2): a click on a worst run runs it again with the seed and opens
/// its waveform.
#[test]
fn click_worst_run_opens_waveform() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    stream(&mut setup, recorded(), 3, "");
    let worst = last_stats().worst[0].clone();
    click(&mut setup.harness, &worst_line(&worst));
    let start = Instant::now();
    while setup.harness.state().waveform().file().is_none() {
        assert!(start.elapsed() < Duration::from_secs(10), "no waveform");
        setup.harness.step();
    }
    let file = setup
        .harness
        .state()
        .waveform()
        .file()
        .unwrap()
        .to_path_buf();
    assert_eq!(
        file.file_name().unwrap(),
        format!("{}.csv", worst.run).as_str()
    );
    assert!(file.starts_with(setup.project.join("results")));
    let calls = setup.calls.lock().unwrap();
    let (job, args) = calls.started.last().unwrap();
    assert_eq!(*job, LiveJob::Rerun);
    let args: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        args[..5],
        ["run", "--mc", &worst.run.to_string(), "--seed", "7"]
    );
}

/// C4 (R2): 0 runs with final statistics: `no runs`, no crash.
#[test]
fn zero_runs_show_no_runs() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    let lines = vec![
        r#"{"kind":"hello","live_version":1}"#.to_string(),
        r#"{"kind":"mc_stats","done":0,"total":0,"meas":{},"yield":null,"worst":[]}"#.to_string(),
    ];
    stream(&mut setup, lines, 0, "");
    assert!(has_label(&setup.harness, NO_RUNS));
    assert!(has_label(&setup.harness, "Finished: no runs"));
    assert!(!has_label(&setup.harness, WORST_HEADING));
}

/// Start needs a selected case.
#[test]
fn start_disabled_without_case() {
    let mut setup = setup();
    click(&mut setup.harness, "File");
    click(&mut setup.harness, "Close project");
    let start = setup.harness.get_by_role_and_label(Role::Button, START_MC);
    assert!(start.accesskit_node().is_disabled());
    assert!(setup.calls.lock().unwrap().started.is_empty());
}

/// Engine with API 2.0 against supported API 1.0: `Incompatible`.
struct Api2;

impl Prober for Api2 {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        Probe::Found(EngineInfo {
            version: "2.0.0".to_string(),
            api: Version { major: 2, minor: 0 },
        })
    }

    fn probe_emu(&self) -> Probe<EmuInfo> {
        Probe::NotFound
    }
}

/// Hovers the start button until `expected` is shown (10 s limit). Fails
/// at once when `wrong` is shown.
fn start_hover_shows(harness: &mut Harness<'_, App>, expected: &str, wrong: &str) {
    let start = harness.get_by_role_and_label(Role::Button, START_MC);
    assert!(start.accesskit_node().is_disabled());
    start.hover();
    let begin = Instant::now();
    while harness.query_by_label(expected).is_none() {
        assert!(
            harness.query_by_label(wrong).is_none(),
            "wrong hover text {wrong:?}"
        );
        assert!(begin.elapsed() < Duration::from_secs(10), "no {expected:?}");
        harness.step();
    }
    assert!(
        harness.query_by_label(wrong).is_none(),
        "{wrong:?} shown too"
    );
}

/// C1 (R1, studio#044): no case: hover text `Select a case first`.
#[test]
fn start_hover_without_case_selects_case() {
    let mut setup = setup();
    click(&mut setup.harness, "File");
    click(&mut setup.harness, "Close project");
    start_hover_shows(&mut setup.harness, SELECT_CASE, STREAM_RUNNING);
}

/// C2 (R2, studio#044): case selected, analysis running: the hover text
/// names the stream, not the case.
#[test]
fn start_hover_while_running_names_stream() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    assert!(setup.harness.state().live().session().is_running());
    start_hover_shows(&mut setup.harness, STREAM_RUNNING, SELECT_CASE);
    assert_eq!(setup.calls.lock().unwrap().started.len(), 1);
}

/// C3 (R3, studio#044): case selected, engine `Incompatible`: the hover
/// text is the engine message (studio#007), not the case.
#[test]
fn start_hover_engine_incompatible_names_engine() {
    let compat = Compat {
        engine_api: Version { major: 1, minor: 0 },
        ..Compat::CURRENT
    };
    let mut setup = setup_with(Some(CompatCheck::new(compat, Arc::new(Api2))));
    let message = setup.harness.state().engine_status().message().unwrap();
    assert!(
        message.starts_with("LoHuWiKa engine 2.0 is not compatible"),
        "{message}"
    );
    assert!(message.ends_with("(STU060)"), "{message}");
    // The status-bar badge shows the message too: count both.
    let before = setup.harness.query_all_by_label(&message).count();
    let start = setup.harness.get_by_role_and_label(Role::Button, START_MC);
    assert!(start.accesskit_node().is_disabled());
    start.hover();
    let begin = Instant::now();
    while setup.harness.query_all_by_label(&message).count() == before {
        assert!(
            setup.harness.query_by_label(SELECT_CASE).is_none(),
            "wrong hover text {SELECT_CASE:?}"
        );
        assert!(
            begin.elapsed() < Duration::from_secs(10),
            "no engine hover text"
        );
        setup.harness.step();
    }
    assert!(setup.harness.query_by_label(SELECT_CASE).is_none());
    assert!(setup.calls.lock().unwrap().started.is_empty());
}

/// C4 (R4, studio#044): the reason function, without a window.
#[test]
fn start_hover_text_reasons() {
    let engine = "LoHuWiKa engine 2.0 is not compatible (STU060)";
    assert_eq!(start_hover_text(false, false, None), Some(SELECT_CASE));
    assert_eq!(start_hover_text(true, true, None), Some(STREAM_RUNNING));
    assert_eq!(start_hover_text(true, false, Some(engine)), Some(engine));
    assert_eq!(start_hover_text(true, false, None), None, "enabled");
    // Edge cases: no case wins over the engine, the stream over the engine.
    assert_eq!(
        start_hover_text(false, false, Some(engine)),
        Some(SELECT_CASE)
    );
    assert_eq!(
        start_hover_text(false, true, Some(engine)),
        Some(SELECT_CASE)
    );
    assert_eq!(
        start_hover_text(true, true, Some(engine)),
        Some(STREAM_RUNNING)
    );
}

/// C11: the program ends before the last run: STU220, the last state stays
/// visible.
#[test]
fn early_end_keeps_last_state() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    let lines: Vec<String> = recorded().into_iter().take(150).collect();
    let shown_stats = lines
        .iter()
        .rev()
        .find_map(|l| match parse_live_line(l).unwrap().line {
            LiveLine::Stats(stats) => Some(stats),
            _ => None,
        })
        .unwrap();
    stream(
        &mut setup,
        lines,
        1,
        "lohuwika: error: --mc: run 149, error E0001 failed\n",
    );
    let harness = &setup.harness;
    assert!(has_label(
        harness,
        "error STU220: live stream ended: lohuwika: error: --mc: run 149, error E0001 failed"
    ));
    let meas = &shown_stats.meas[0];
    assert!(has_label(
        harness,
        &format!("{}: {}", meas.name, stats_line(meas))
    ));
    assert!(has_label(harness, WORST_HEADING));
}

/// Recorded stream of `lohuwika live` (studio#041) before the first line
/// with `stop`.
fn layout_lines(stop: &str) -> Vec<String> {
    let file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../studio-core/tests/data/live/layout.jsonl");
    let text = fs::read_to_string(file).unwrap();
    let lines = text.lines().take_while(|l| !l.contains(stop));
    lines.map(str::to_string).collect()
}

/// studio#041 C5 (R3): the error of a board that cannot be read is a status
/// line; table and statistics of the state before stay.
#[test]
fn unreadable_board_is_a_status_line() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    stream(&mut setup, layout_lines(r#""board_rev":3"#), 0, "");
    let harness = &setup.harness;
    let error = "error E1420: cannot read board after save (error E0701: 'layout.kicad_pcb' is \
                 not a KiCad 10 board (line 13: string not closed))";
    assert!(has_label(harness, error));
    assert!(has_label(harness, LAYOUT_HEADING));
    assert!(has_label(harness, "bad 0  findings 0  good 0  ok 1"));
    assert!(has_label(harness, "distance_mm"));
    assert!(harness.query_by_label_contains("drop: min").is_some());
    assert_eq!(
        harness.query_all_by_label("of board state 1").count(),
        2,
        "both tables are older than the error"
    );
}

/// studio#041 C4 (R2): a check with another name is one more table; more
/// than [`MAX_CHANGES`] values are cut.
#[test]
fn unknown_check_is_a_table() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    let entry = r#"{"name":"X1","key":"k","before":1,"after":2,"trend":null}"#;
    let many = vec![entry; MAX_CHANGES + 5].join(",");
    let lines = vec![
        r#"{"kind":"hello","live_version":1,"board_rev":0}"#.to_string(),
        format!(
            r#"{{"kind":"layout","board_rev":0,"check":"magic","summary":{{"a":1}},"changed":[{many}]}}"#
        ),
        r#"{"kind":"layout","board_rev":0,"check":"calm","summary":{},"changed":[]}"#.to_string(),
    ];
    stream(&mut setup, lines, 0, "");
    let harness = &setup.harness;
    assert!(has_label(harness, "magic"));
    assert!(has_label(harness, "a 1"));
    assert!(has_label(harness, "calm"));
    assert!(has_label(harness, NO_CHANGES));
    assert_eq!(harness.query_all_by_label("X1").count(), MAX_CHANGES);
    assert!(has_label(harness, "and 5 more"));
    // No runs came, and none are awaited.
    assert!(!has_label(harness, NO_RUNS));
}

mod speed_medium {
    use super::*;

    /// studio#041 C3 (R2): the changed values are marked, and after 2 s no
    /// longer; the values stay.
    #[test]
    fn changed_values_are_marked_for_2_s() {
        let mut setup = setup();
        click(&mut setup.harness, START_MC);
        stream(&mut setup, layout_lines(r#""board_rev":2"#), 0, "");
        let shown = Instant::now();
        let marks = |h: &Harness<'_, App>| h.query_all_by_label(NEW_MARK).count();
        // 8 values of `decoupling` and 2 of `crossings`.
        assert_eq!(marks(&setup.harness), 10);
        while marks(&setup.harness) > 0 {
            assert!(shown.elapsed() < Duration::from_secs(10), "still marked");
            setup.harness.step();
        }
        let on = shown.elapsed();
        assert!(on > Duration::from_millis(1000), "{on:?}");
        assert!(has_label(&setup.harness, "distance_mm"));
        assert_eq!(setup.harness.query_all_by_label("4.5").count(), 3);
    }
}

/// C7 (R4): 1000 runs stream in 1 s; every frame stays under 50 ms.
/// Clock: CPU time of this thread, as `speed_medium::waveform_redraw_*`
/// (studio#029): wall time depends on other work of the machine. Wall
/// time is printed.
#[test]
fn frames_under_50_ms_while_1000_runs_stream() {
    let mut setup = setup();
    click(&mut setup.harness, START_MC);
    let hello = r#"{"kind":"hello","live_version":1}"#.to_string();
    setup.calls.lock().unwrap().lines.push(hello);
    let stats = recorded()
        .last()
        .unwrap()
        .replace(r#""total":200"#, r#""total":1000"#);
    let run = recorded()[1].clone();
    let start = Instant::now();
    let mut sent = 0;
    let mut cpu = Vec::new();
    let mut wall = Vec::new();
    while sent < 1000 {
        let due = (start.elapsed().as_millis() as usize).min(1000);
        {
            let mut calls = setup.calls.lock().unwrap();
            while sent < due {
                calls.lines.push(run.clone());
                sent += 1;
                if sent % 25 == 0 {
                    calls
                        .lines
                        .push(stats.replace(r#""done":200"#, &format!(r#""done":{sent}"#)));
                }
            }
        }
        let (c, w) = (ThreadTime::now(), Instant::now());
        setup.harness.step();
        cpu.push(c.elapsed());
        wall.push(w.elapsed());
    }
    let runs = setup
        .harness
        .state()
        .live()
        .session()
        .state()
        .summary()
        .runs;
    assert_eq!(runs, 1000);
    cpu.sort();
    wall.sort();
    let max = cpu[cpu.len() - 1];
    println!(
        "{} frames, CPU time median {:?} max {max:?}, wall time median {:?} max {:?}",
        cpu.len(),
        cpu[cpu.len() / 2],
        wall[wall.len() / 2],
        wall[wall.len() - 1]
    );
    assert!(max < Duration::from_millis(50), "max {max:?}");
    assert!(setup.harness.query_by_label(STOP_STREAM).is_some());
}
