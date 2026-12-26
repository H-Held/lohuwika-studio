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
    App, LIVE_BUTTON, LIVE_HEADING, NAME_LABEL, START_MC, STOP_STREAM, WORST_HEADING,
};
use studio_core::{
    CaseChecker, CheckOutcome, Error, FolderDialog, LiveEnd, LiveEngine, LiveJob, LiveLine,
    NO_RUNS, RunEvent, RunHandle, RunRequest, Runner, parse_live_line, stats_line, worst_line,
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
    .with_live_engine(Box::new(FakeEngine(Arc::clone(&calls))));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1000.0));
    harness.run();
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
