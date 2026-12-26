// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! studio#005: progress panel of the run view. The runner is an in-process
//! fake that hands out the stderr lines the test gives it.

use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpu_time::ThreadTime;

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::App;
use studio_core::{
    Error, FolderDialog, PROJECT_FILE, RunEvent, RunHandle, RunRequest, Runner, StderrLine,
    WAITING, parse_line,
};

struct Answer(std::path::PathBuf);

impl FolderDialog for Answer {
    fn pick_folder(&mut self, _title: &str) -> Option<std::path::PathBuf> {
        Some(self.0.clone())
    }
}

#[derive(Default)]
struct Script {
    lines: VecDeque<StderrLine>,
    active: bool,
    /// End state once the test sets it.
    end: Option<RunEvent>,
}

/// Runner that gives the queued lines; never blocks.
struct ScriptRunner {
    script: Arc<Mutex<Script>>,
    last: RunEvent,
}

impl Runner for ScriptRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let mut script = self.script.lock().unwrap();
        script.active = true;
        script.end = None;
        self.last = RunEvent::Running;
        Ok(RunHandle {
            result: request.results_dir.join("fake.csv"),
            case: request.case,
        })
    }

    fn stop(&mut self) {
        let mut script = self.script.lock().unwrap();
        if script.active {
            script.end = Some(RunEvent::Stopped);
        }
    }

    fn poll(&mut self) -> RunEvent {
        let mut script = self.script.lock().unwrap();
        // Lines first: the end comes only after every line was taken.
        if script.active
            && script.lines.is_empty()
            && let Some(end) = script.end.clone()
        {
            script.active = false;
            self.last = end;
        }
        self.last.clone()
    }

    fn take_lines(&mut self) -> Vec<StderrLine> {
        self.script.lock().unwrap().lines.drain(..).collect()
    }
}

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    script: Arc<Mutex<Script>>,
}

/// Project `P` with case `rc.cir`, opened in the app; Run clicked.
fn setup_running() -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("P");
    for folder in studio_core::PROJECT_FOLDERS {
        fs::create_dir_all(dir.join(folder)).unwrap();
    }
    fs::write(
        dir.join(PROJECT_FILE),
        "studio_project_format = \"1.0\"\nname = \"P\"\n",
    )
    .unwrap();
    let script = Arc::new(Mutex::new(Script::default()));
    let runner = ScriptRunner {
        script: script.clone(),
        last: RunEvent::Idle,
    };
    let cases = dir.join("cases");
    let app = App::new(Box::new(Answer(dir)), None, None, Box::new(runner));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Open project")
        .click();
    harness.run();
    fs::write(cases.join("rc.cir"), "* rc\n").unwrap();
    harness.run();
    harness.get_by_label("rc.cir").click();
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Run").click();
    harness.run();
    assert!(harness.state().run().is_running());
    Setup {
        _parent: parent,
        harness,
        script,
    }
}

fn progress_line(fraction: f64, status: &str, period: &str, hits: u64, misses: u64) -> String {
    format!(
        r#"{{"schema":1,"event":"progress","wall_s":1.0,"t":0.001,"t_stop":0.002,"fraction":{fraction},"steps":10,"rejected":0,"newton_iters":30,"eta_s":null,"eta_quality":null,"patterns":{{"enabled":true,"probe":"v(out)","status":"{status}","period_s":{period},"settled_at_s":null,"edges_seen":4,"cycles_compared":3,"cache":{{"enabled":true,"hits":{hits},"misses":{misses},"recomputed":0,"dropped":0}}}}}}"#
    )
}

fn push(s: &Setup, line: &str) {
    s.script.lock().unwrap().lines.push_back(parse_line(line));
}

fn has(harness: &Harness<'_, App>, text: &str) -> bool {
    harness.query_by_label(text).is_some()
}

/// Label of the progress bar.
fn bar(harness: &Harness<'_, App>) -> String {
    harness
        .get_by_role(Role::ProgressIndicator)
        .accesskit_node()
        .label()
        .unwrap_or_default()
}

/// C5: events 0.25 and 0.5 give `50 %` and the pattern and cache lines;
/// `period_s` `null` gives `-`. `Finished` shows 100 %.
#[test]
fn progress_panel() {
    let mut s = setup_running();
    push(&s, &progress_line(0.25, "searching", "null", 0, 0));
    s.harness.run();
    assert_eq!(bar(&s.harness), "25 %");
    assert!(has(&s.harness, "Pattern: searching, period - s"));
    assert!(has(&s.harness, "Cache: 0 hits, 0 misses"));
    push(&s, &progress_line(0.5, "settled", "0.001", 10, 2));
    s.harness.run();
    assert_eq!(bar(&s.harness), "50 %");
    assert!(has(&s.harness, "Pattern: settled, period 0.001 s"));
    assert!(has(&s.harness, "Cache: 10 hits, 2 misses"));
    s.script.lock().unwrap().end = Some(RunEvent::Finished {
        result: "fake.csv".into(),
    });
    s.harness.run();
    assert_eq!(bar(&s.harness), "100 %");
}

/// C6: before the first event the bar waits and shows no percent; a
/// smaller value later does not move it back.
#[test]
fn progress_waiting() {
    let mut s = setup_running();
    assert_eq!(bar(&s.harness), WAITING);
    assert!(!bar(&s.harness).contains('%'));
    assert!(has(&s.harness, "Pattern: -, period - s"));
    assert!(has(&s.harness, "Cache: - hits, - misses"));
    push(&s, &progress_line(0.5, "settled", "0.001", 1, 1));
    push(&s, &progress_line(0.3, "settled", "0.001", 1, 1));
    s.harness.run();
    assert_eq!(bar(&s.harness), "50 %");
    s.harness
        .get_by_role_and_label(Role::Button, "Stop")
        .click();
    s.harness.run();
    assert_eq!(s.harness.state().run().state(), &RunEvent::Stopped);
    assert_eq!(bar(&s.harness), "50 %");
}

/// No panel before the first run.
#[test]
fn progress_hidden_when_idle() {
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("P");
    for folder in studio_core::PROJECT_FOLDERS {
        fs::create_dir_all(dir.join(folder)).unwrap();
    }
    let runner = ScriptRunner {
        script: Arc::default(),
        last: RunEvent::Idle,
    };
    let app = App::new(Box::new(Answer(dir)), None, None, Box::new(runner));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Open project")
        .click();
    harness.run();
    assert!(harness.query_by_role(Role::ProgressIndicator).is_none());
}

/// C11: 100 events in 1 s at the frame rate of a run (`RUN_REPAINT`, 50
/// ms): the shown value changes at least 10 times, reaches 100 %, and
/// `frame_time` gives each frame. Returns the slowest frame.
fn progress_rate_slowest(frame_time: impl Fn(&mut dyn FnMut()) -> Duration) -> Duration {
    let mut s = setup_running();
    let script = s.script.clone();
    let feeder = std::thread::spawn(move || {
        for n in 1..=100_u32 {
            let line = progress_line(f64::from(n) / 100.0, "searching", "null", 0, 0);
            script.lock().unwrap().lines.push_back(parse_line(&line));
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let mut shown = Vec::new();
    let mut slowest = Duration::ZERO;
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(1500) {
        slowest = slowest.max(frame_time(&mut || s.harness.step()));
        let text = bar(&s.harness);
        if shown.last() != Some(&text) {
            shown.push(text);
        }
        // Frames as the app asks for them while running (RUN_REPAINT).
        std::thread::sleep(Duration::from_millis(50));
    }
    feeder.join().unwrap();
    s.harness.step();
    assert_eq!(bar(&s.harness), "100 %");
    assert!(shown.len() >= 10, "{shown:?}");
    slowest
}

/// C11, each frame under 50 ms. Clock: CPU time of the GUI thread, as
/// `live::frames_under_50_ms_while_1000_runs_stream` (studio#022) and
/// `speed_medium::waveform_redraw_20_signals_1e6_points` (studio#029).
/// TC-058-1: was wall time, which failed on busy Windows runners although
/// the code did not change (245 ms in CI run 51920512216, again in
/// 51941646481). Limit unchanged. A frame that blocks (sleeps) uses no CPU:
/// `speed_slow::progress_rate_wall_time` checks that. Windows
/// (`GetThreadTimes`): resolution one tick, about 15.6 ms.
#[test]
fn progress_rate() {
    let slowest = progress_rate_slowest(|frame| {
        let start = ThreadTime::now();
        frame();
        start.elapsed()
    });
    assert!(slowest < Duration::from_millis(50), "CPU time {slowest:?}");
}

mod speed_slow {
    use std::time::{Duration, Instant};

    use super::progress_rate_slowest;

    /// C11 as the user feels it: wall time, each frame under 50 ms, also a
    /// frame that blocks (TC-058-1). Fails when other work shares the
    /// CPU: full run step 2 runs it alone (docs/TESTING.md).
    #[test]
    fn progress_rate_wall_time() {
        let slowest = progress_rate_slowest(|frame| {
            let start = Instant::now();
            frame();
            start.elapsed()
        });
        assert!(slowest < Duration::from_millis(50), "wall time {slowest:?}");
    }
}
