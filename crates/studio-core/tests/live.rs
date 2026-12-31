// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#022: live Monte Carlo view. A fake TCP server replays a recorded
//! stream of the real `lohuwika run --mc 200 --seed 7 --live stdout
//! tests/data/live/rc-mc.cir` (LoHuWiKa#112); the process path uses the
//! helper `fake-engine` (`live` command); the real program in the ignored
//! test.

use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, sleep};
use std::time::{Duration, Instant};

use studio_core::{
    CliLiveEngine, Error, LiveEnd, LiveEngine, LiveJob, LiveLine, LiveSession, LiveState,
    LiveStatus, NO_RUNS, UPDATE_INTERVAL, UPDATES_PER_SECOND, max_per_second, parse_live_line,
    short_number, stats_line, worst_line,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/live")
        .join(name)
}

fn recorded() -> Vec<String> {
    fs::read_to_string(data("mc200.jsonl"))
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// Accepts one reader and writes `lines`, `delay` apart, then closes.
fn server(lines: Vec<String>, delay: Duration) -> (u16, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let thread = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        for line in lines {
            if writeln!(stream, "{line}").is_err() {
                return;
            }
            sleep(delay);
        }
    });
    (port, thread)
}

/// Polls until the stream no longer runs; fails after 10 s.
fn wait_end(session: &mut LiveSession) {
    let start = Instant::now();
    while session.is_running() || session.rerun_running() {
        assert!(start.elapsed() < Duration::from_secs(10), "no end");
        session.poll(Instant::now());
        sleep(Duration::from_millis(5));
    }
}

fn cli_session() -> LiveSession {
    LiveSession::new(Box::new(CliLiveEngine::with_lookup(
        Some(PathBuf::from(FAKE)),
        None,
        None,
    )))
}

fn last_stats() -> studio_core::McStats {
    let lines = recorded();
    match parse_live_line(lines.last().unwrap()).unwrap().line {
        LiveLine::Stats(stats) => stats,
        other => panic!("not stats: {other:?}"),
    }
}

/// C1 (R1, R2): the replayed stream gives the histograms, statistics, yield
/// and worst runs of its last `mc_stats`.
#[test]
fn replay_shows_last_stats() {
    let (port, server) = server(recorded(), Duration::ZERO);
    let mut session = cli_session();
    session.attach(port);
    assert_eq!(session.status(), &LiveStatus::Running);
    wait_end(&mut session);
    server.join().unwrap();
    assert_eq!(session.status(), &LiveStatus::Finished);
    let shown = session.shown();
    let expected = last_stats();
    assert_eq!(shown.stats.as_ref(), Some(&expected));
    assert_eq!(expected.done, 200);
    let names: Vec<&str> = expected.meas.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["vend", "vhalf"]);
    for meas in &expected.meas {
        assert_eq!(meas.counts.len(), 20);
        assert_eq!(meas.edges.len(), 21);
        assert_eq!(meas.counts.iter().sum::<u64>(), 200);
    }
    assert_eq!(shown.runs, 200);
    assert_eq!(shown.seed, Some(7));
    assert_eq!(shown.progress_text(), "200 of 200 runs");
    let part = expected.yield_part.unwrap();
    assert_eq!(shown.yield_text(), format!("Yield {:.1} %", part * 100.0));
    assert_eq!(shown.worst().len(), 10);
    assert!(shown.worst()[0].margin <= shown.worst()[9].margin);
}

/// C1 (R1): Studio starts `run --mc <n> --live stdout <case>` and reads
/// its standard output.
#[test]
fn start_runs_mc_with_live_stdout() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("args.log");
    let case = dir.path().join("a.cir");
    fs::write(
        &case,
        format!(
            "live 3 0 {}\nargs {}\n",
            data("mc200.jsonl").display(),
            log.display()
        ),
    )
    .unwrap();
    let mut session = cli_session();
    session.start(&case, 200, dir.path());
    wait_end(&mut session);
    // Exit 3 (yield below n) is a normal end.
    assert_eq!(session.status(), &LiveStatus::Finished);
    assert_eq!(session.shown().stats.as_ref(), Some(&last_stats()));
    let args = fs::read_to_string(&log).unwrap();
    assert_eq!(
        args.trim_end(),
        format!("run\t--mc\t200\t--live\tstdout\t{}", case.display())
    );
}

/// C2 (R1): another `live_version`: STU221, nothing shown, no line read
/// after it.
#[test]
fn version_2_is_rejected() {
    let mut lines = recorded();
    lines[0] = r#"{"kind":"hello","live_version":2}"#.to_string();
    let (port, server) = server(lines, Duration::ZERO);
    let mut session = cli_session();
    session.attach(port);
    wait_end(&mut session);
    server.join().unwrap();
    let LiveStatus::Failed(error) = session.status() else {
        panic!("status {:?}", session.status());
    };
    assert_eq!(error.code(), "STU221");
    assert_eq!(
        error.to_string(),
        "live stream version 2 not supported (need 1)"
    );
    assert_eq!(session.shown().stats, None);
    assert_eq!(session.shown().runs, 0);
}

/// C2 (R1): a later line never undoes STU221.
#[test]
fn lines_after_unsupported_hello_are_ignored() {
    let mut state = LiveState::default();
    state.apply(r#"{"kind":"hello","live_version":"1"}"#);
    for line in recorded().iter().skip(1) {
        state.apply(line);
    }
    assert_eq!(
        state.unsupported().map(ToString::to_string).as_deref(),
        Some(r#"live stream version "1" not supported (need 1)"#)
    );
    assert_eq!(state.summary().stats, None);
    assert_eq!(state.ignored, 202);
}

/// Lines before `hello` and unknown kinds are skipped.
#[test]
fn lines_before_hello_and_unknown_kinds_skipped() {
    let lines = recorded();
    let mut state = LiveState::default();
    state.apply(&lines[1]);
    assert!(!state.has_hello());
    assert_eq!(state.summary().runs, 0);
    state.apply(&lines[0]);
    state.apply(r#"{"kind":"layout","check":"decoupling"}"#);
    state.apply("not json");
    state.apply(&lines[1]);
    assert_eq!(state.summary().runs, 1);
    assert_eq!(state.ignored, 3);
}

fn rerun_project() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("args.log");
    let case = dir.path().join("a.cir");
    fs::write(
        &case,
        format!(
            "live 0 0 {}\nargs {}\n",
            data("mc200.jsonl").display(),
            log.display()
        ),
    )
    .unwrap();
    (dir, case, log)
}

/// C3 (R2): a click on a worst run runs it again with the seed of the
/// analysis and gives its result file for the waveform view.
#[test]
fn open_worst_run_reruns_with_seed() {
    let (dir, case, log) = rerun_project();
    let results = dir.path().join("results");
    let mut session = cli_session();
    session.start(&case, 200, &results);
    wait_end(&mut session);
    assert!(session.can_open_runs());
    let run = session.shown().worst()[0].run;
    session.open_run(run);
    assert!(session.rerun_running());
    wait_end(&mut session);
    let opened = session.take_opened().unwrap();
    assert_eq!(opened.file_name().unwrap(), format!("{run}.csv").as_str());
    assert!(opened.parent().unwrap().starts_with(&results));
    assert!(
        fs::read_to_string(&opened)
            .unwrap()
            .ends_with(&format!(",{run}\n"))
    );
    let args = fs::read_to_string(&log).unwrap();
    let rerun = args.lines().nth(1).unwrap();
    let mut out = opened.parent().unwrap().as_os_str().to_owned();
    out.push(std::path::MAIN_SEPARATOR_STR);
    assert_eq!(
        rerun,
        format!(
            "run\t--mc\t{run}\t--seed\t7\t-o\t{}\t{}",
            out.to_string_lossy(),
            case.display()
        )
    );
    // A second click takes the file: no new run.
    session.open_run(run);
    assert!(!session.rerun_running());
    assert_eq!(session.take_opened(), Some(opened));
    assert_eq!(fs::read_to_string(&log).unwrap().lines().count(), 2);
}

/// C3 (R2): an attached stream has no netlist: no rerun, nothing opened.
#[test]
fn open_run_needs_started_analysis() {
    let (port, server) = server(recorded(), Duration::ZERO);
    let mut session = cli_session();
    session.attach(port);
    wait_end(&mut session);
    server.join().unwrap();
    assert!(!session.can_open_runs());
    session.open_run(1);
    assert!(!session.rerun_running());
    assert_eq!(session.take_opened(), None);
}

/// C4 (R2): 0 runs with final statistics: `no runs`, finished.
#[test]
fn zero_runs_show_no_runs() {
    let lines = vec![
        r#"{"kind":"hello","live_version":1}"#.to_string(),
        r#"{"kind":"mc_stats","done":0,"total":0,"meas":{"amp":{"min":null,"max":null,"mean":null,"sigma":null,"hist":{"edges":[],"counts":[]}}},"yield":null,"worst":[]}"#.to_string(),
    ];
    let (port, server) = server(lines, Duration::ZERO);
    let mut session = cli_session();
    session.attach(port);
    wait_end(&mut session);
    server.join().unwrap();
    assert_eq!(session.status(), &LiveStatus::Finished);
    let shown = session.shown();
    assert!(shown.no_runs());
    assert_eq!(shown.progress_text(), NO_RUNS);
    assert_eq!(shown.yield_text(), "Yield -");
    assert!(shown.worst().is_empty());
    let meas = &shown.stats.as_ref().unwrap().meas[0];
    assert_eq!(stats_line(meas), "min -  max -  mean -  σ -");
}

/// In-process engine: the test hands out lines and ends the analysis.
#[derive(Default)]
struct Feed {
    lines: Vec<String>,
    end: Option<LiveEnd>,
    started: Vec<Vec<OsString>>,
}

struct FakeEngine(Arc<Mutex<Feed>>);

impl LiveEngine for FakeEngine {
    fn start(&mut self, _job: LiveJob, args: &[OsString]) -> Result<(), Error> {
        self.0.lock().unwrap().started.push(args.to_vec());
        Ok(())
    }

    fn stop(&mut self, _job: LiveJob) {}

    fn lines(&mut self, _job: LiveJob) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().lines)
    }

    fn poll(&mut self, _job: LiveJob) -> Option<LiveEnd> {
        self.0.lock().unwrap().end.take()
    }
}

fn run_line(run: u64) -> String {
    format!(
        r#"{{"kind":"mc_run","run":{run},"seed":1,"values":{{}},"meas":{{"amp":1.0}},"checks":{{}}}}"#
    )
}

fn stats_of(done: u64) -> String {
    format!(
        r#"{{"kind":"mc_stats","done":{done},"total":1000,"meas":{{}},"yield":null,"worst":[]}}"#
    )
}

/// 1000 runs and their statistics in 1 s of simulated time, one poll per
/// line: the times of the view updates.
fn update_times(interval: Duration) -> Vec<Instant> {
    let feed = Arc::new(Mutex::new(Feed::default()));
    let mut session = LiveSession::new(Box::new(FakeEngine(feed.clone()))).with_interval(interval);
    session.start(Path::new("a.cir"), 1000, Path::new("results"));
    assert_eq!(feed.lock().unwrap().started.len(), 1);
    let start = Instant::now();
    feed.lock()
        .unwrap()
        .lines
        .push(r#"{"kind":"hello","live_version":1}"#.to_string());
    for k in 1..=1000 {
        feed.lock()
            .unwrap()
            .lines
            .extend([run_line(k), stats_of(k)]);
        session.poll(start + Duration::from_millis(k));
    }
    assert_eq!(session.state().summary().runs, 1000);
    session.update_times()
}

/// C8 (R4): at most 10 updates per second while 1000 lines stream.
#[test]
fn view_updates_at_most_10_per_second() {
    let times = update_times(UPDATE_INTERVAL);
    assert!(
        max_per_second(&times) <= UPDATES_PER_SECOND,
        "{}",
        times.len()
    );
    assert!(times.len() >= UPDATES_PER_SECOND);
}

/// C8 (R4): a view that updates on every line is detected.
#[test]
fn update_on_every_line_is_detected() {
    let times = update_times(Duration::ZERO);
    assert!(max_per_second(&times) > UPDATES_PER_SECOND);
}

/// C11: the server closes early: STU220, the last state stays visible.
#[test]
fn stream_closed_early_keeps_last_state() {
    let lines: Vec<String> = recorded().into_iter().take(150).collect();
    let (port, server) = server(lines, Duration::ZERO);
    let mut session = cli_session();
    session.attach(port);
    wait_end(&mut session);
    server.join().unwrap();
    let LiveStatus::Failed(error) = session.status() else {
        panic!("status {:?}", session.status());
    };
    assert_eq!(error.code(), "STU220");
    assert_eq!(error.to_string(), "live stream ended: connection closed");
    let shown = session.shown();
    assert_eq!(shown.runs, 148);
    assert!(shown.stats.as_ref().is_some_and(|s| s.done < 200));
}

/// C11: the program ends with an error before the last run: STU220 with
/// its error line.
#[test]
fn engine_error_ends_stream() {
    let dir = tempfile::tempdir().unwrap();
    let part = dir.path().join("part.jsonl");
    fs::write(&part, recorded()[..50].join("\n")).unwrap();
    let case = dir.path().join("a.cir");
    fs::write(&case, format!("live 1 0 {}\n", part.display())).unwrap();
    let mut session = cli_session();
    session.start(&case, 200, dir.path());
    wait_end(&mut session);
    let LiveStatus::Failed(error) = session.status() else {
        panic!("status {:?}", session.status());
    };
    assert_eq!(error.code(), "STU220");
    assert_eq!(
        error.to_string(),
        "live stream ended: lohuwika: error: fake live failed"
    );
    assert_eq!(session.shown().runs, 48);
}

/// R1: nothing listens on the port: STU222, nothing shown.
#[test]
fn attach_to_closed_port_fails() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let mut session = cli_session();
    session.attach(port);
    let LiveStatus::Failed(error) = session.status() else {
        panic!("status {:?}", session.status());
    };
    assert_eq!(error.code(), "STU222");
    assert!(
        error.to_string().starts_with(&format!(
            "cannot connect to the live stream on port {port}: "
        )),
        "{error}"
    );
    assert_eq!(session.shown().stats, None);
}

/// Stop: the stream ends at once, the last state stays, status `Stopped`.
#[test]
fn stop_keeps_last_state() {
    let (port, _server) = server(recorded(), Duration::from_millis(5));
    let mut session = cli_session();
    session.attach(port);
    let start = Instant::now();
    while session.shown().runs < 5 {
        assert!(start.elapsed() < Duration::from_secs(10));
        session.poll(Instant::now());
        sleep(Duration::from_millis(10));
    }
    session.stop();
    assert_eq!(session.status(), &LiveStatus::Stopped);
    let runs = session.shown().runs;
    assert!((5..200).contains(&runs), "{runs}");
    sleep(Duration::from_millis(50));
    session.poll(Instant::now());
    assert_eq!(session.shown().runs, runs);
}

fn with_rev(line: &str, rev: u64) -> String {
    format!(r#"{{"board_rev":{rev},{}"#, &line[1..])
}

/// C9 (R5): lines of rev 3, then rev 2: rev 2 is ignored.
#[test]
fn older_board_rev_ignored() {
    let mut state = LiveState::default();
    state.apply(r#"{"kind":"hello","live_version":1}"#);
    state.apply(&with_rev(&run_line(1), 3));
    state.apply(&with_rev(&stats_of(1), 3));
    state.apply(&with_rev(&run_line(1), 2));
    state.apply(&with_rev(&stats_of(7), 2));
    assert_eq!(state.summary().board_rev, Some(3));
    assert_eq!(state.summary().runs, 1);
    assert_eq!(state.summary().stats.as_ref().unwrap().done, 1);
    assert_eq!(state.ignored, 2);
}

/// C10 (R5): lines of rev 2, then rev 3: rev 3 replaces rev 2.
#[test]
fn newer_board_rev_shown() {
    let mut state = LiveState::default();
    state.apply(r#"{"kind":"hello","live_version":1}"#);
    state.apply(&with_rev(&run_line(1), 2));
    state.apply(&with_rev(&run_line(2), 2));
    state.apply(&with_rev(&stats_of(2), 2));
    state.apply(&with_rev(&run_line(1), 3));
    assert_eq!(state.summary().board_rev, Some(3));
    assert_eq!(state.summary().runs, 1);
    assert_eq!(state.summary().stats, None);
    state.apply(&with_rev(&stats_of(1), 3));
    assert_eq!(state.summary().stats.as_ref().unwrap().done, 1);
    assert_eq!(state.ignored, 0);
}

/// Texts of numbers and worst runs.
#[test]
fn number_texts() {
    assert_eq!(short_number(Some(0.673_495_419_758_386_7)), "0.6735");
    assert_eq!(short_number(Some(-0.224_923_662_639_777_1)), "-0.2249");
    assert_eq!(short_number(Some(1.234_56e-7)), "1.235e-7");
    assert_eq!(short_number(Some(0.0)), "0");
    assert_eq!(short_number(None), "-");
    let worst = studio_core::WorstRun {
        run: 46,
        check: "amp".to_string(),
        margin: Some(-0.79),
    };
    assert_eq!(worst_line(&worst), "run 46  amp  margin -0.79");
}

/// The limit of the update test itself: 11 updates 100 ms apart are 10 in
/// any one second.
#[test]
fn max_per_second_counts_a_half_open_second() {
    let start = Instant::now();
    let times: Vec<Instant> = (0..=10).map(|k| start + UPDATE_INTERVAL * k).collect();
    assert_eq!(max_per_second(&times), 10);
    let fast: Vec<Instant> = (0..20).map(|k| start + Duration::from_millis(k)).collect();
    assert_eq!(max_per_second(&fast), 20);
    assert_eq!(max_per_second(&[]), 0);
}

/// studio#022 with the real `lohuwika` (LoHuWiKa#112): a started analysis
/// ends with the statistics of all runs, and the rerun of the worst run
/// gives its result file.
#[test]
#[ignore = "needs LOHUWIKA_BIN (LoHuWiKa with --live, LoHuWiKa#112)"]
fn needs_engine_live() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("rc-mc.cir");
    fs::copy(data("rc-mc.cir"), &case).unwrap();
    let mut session = LiveSession::new(Box::new(CliLiveEngine::with_lookup(
        Some(PathBuf::from(engine)),
        None,
        None,
    )));
    session.start(&case, 50, dir.path());
    wait_end(&mut session);
    assert_eq!(session.status(), &LiveStatus::Finished);
    let shown = session.shown().clone();
    let stats = shown.stats.as_ref().unwrap();
    assert_eq!((stats.done, stats.total), (50, 50));
    assert_eq!(shown.runs, 50);
    for meas in &stats.meas {
        assert_eq!(meas.counts.iter().sum::<u64>(), 50, "{}", meas.name);
    }
    let run = shown.worst()[0].run;
    session.open_run(run);
    wait_end(&mut session);
    assert_eq!(session.rerun_error(), None);
    let opened = session.take_opened().unwrap();
    assert!(fs::read_to_string(opened).unwrap().starts_with("time,"));
}

/// Lines of a process that ended before anybody read them are not lost.
#[test]
fn lines_before_the_end_are_kept() {
    let mut engine = CliLiveEngine::with_lookup(Some(PathBuf::from(FAKE)), None, None);
    let job = LiveJob::Analysis;
    engine.start(job, &[OsString::from("--version")]).unwrap();
    let start = Instant::now();
    let end = loop {
        if let Some(end) = engine.poll(job) {
            break end;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "no end");
        sleep(Duration::from_millis(5));
    };
    assert_eq!(end.exit_code, Some(0));
    assert_eq!(engine.lines(job), ["LoHuWiKa 0.0.9-fake"]);
    assert!(engine.lines(job).is_empty());
}
