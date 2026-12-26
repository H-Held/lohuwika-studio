// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#005: live progress from `lohuwika run --progress=json` (format of
//! LoHuWiKa#019, schema 1). Parser and state without a process; runs with the
//! test helper `fake-engine`; one test with the real `lohuwika` (`LOHUWIKA_BIN`).

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use studio_core::{
    CliRunner, Error, EventKind, LINE_LIMIT, Patterns, Progress, ProgressEvent, RawLine,
    RunControl, RunEvent, RunRequest, Runner, StderrLine, WAITING, parse_line, read_lines,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

/// Lines as in LoHuWiKa `docs/integration/PROGRESS_JSON.md`.
const START: &str = r#"{"schema":1,"event":"start","version":"0.1.0-dev","wall_s":0.0004,"t":0.0,"t_stop":0.002,"fraction":0.0,"steps":0,"rejected":0,"newton_iters":0,"eta_s":null,"eta_quality":null,"nodes":6,"elements":10,"patterns":{"enabled":true,"probe":"v(out)","status":"searching","period_s":null,"settled_at_s":null,"edges_seen":0,"cycles_compared":0,"cache":{"enabled":false,"hits":0,"misses":0,"recomputed":0,"dropped":0}}}"#;
const DONE: &str = r#"{"schema":1,"event":"done","status":"ok","exit_code":0,"code":null,"message":null,"wall_s":0.17,"t":0.002,"t_stop":0.002,"fraction":1.0,"steps":63051,"rejected":6196,"newton_iters":157652,"eta_s":null,"eta_quality":null,"patterns":{"enabled":true,"probe":"v(out)","status":"settled","period_s":1e-05,"settled_at_s":0.0011,"edges_seen":80,"cycles_compared":78,"cache":{"enabled":false,"hits":0,"misses":0,"recomputed":0,"dropped":0}}}"#;

/// A `progress` line with `fraction` (JSON text, may be `null`).
fn progress_line(fraction: &str) -> String {
    format!(
        r#"{{"schema":1,"event":"progress","wall_s":1.0,"t":0.001,"t_stop":0.002,"fraction":{fraction},"steps":10,"rejected":0,"newton_iters":30,"eta_s":null,"eta_quality":null,"patterns":{{"enabled":true,"probe":"v(out)","status":"settled","period_s":0.001,"settled_at_s":0.0005,"edges_seen":4,"cycles_compared":3,"cache":{{"enabled":true,"hits":10,"misses":2,"recomputed":0,"dropped":0}}}}}}"#
    )
}

fn event(line: &str) -> ProgressEvent {
    match parse_line(line) {
        StderrLine::Event(event) => event,
        other => panic!("not an event: {other:?}"),
    }
}

/// Project-like folder; `case` writes a fake-engine command and its lines file.
struct Folder {
    dir: tempfile::TempDir,
}

impl Folder {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("cases")).unwrap();
        fs::create_dir(dir.path().join("results")).unwrap();
        Self { dir }
    }

    /// Case `progress <code> <ms> <lines>`, logging the arguments.
    fn progress_case(&self, code: u8, ms: u64, lines: &[String]) -> PathBuf {
        let file = self.dir.path().join("lines.txt");
        fs::write(&file, lines.join("\n") + "\n").unwrap();
        self.case(&format!("progress {code} {ms} {}", file.display()))
    }

    fn case(&self, command: &str) -> PathBuf {
        let path = self.dir.path().join("cases").join("rc.cir");
        fs::write(&path, format!("{command}\nargs {}\n", self.log().display())).unwrap();
        path
    }

    fn log(&self) -> PathBuf {
        self.dir.path().join("args.log")
    }

    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .map(|line| line.split('\t').map(str::to_string).collect())
            .collect()
    }

    fn results(&self) -> PathBuf {
        self.dir.path().join("results")
    }
}

fn fake_control() -> RunControl {
    RunControl::new(Box::new(CliRunner::with_lookup(
        Some(PathBuf::from(FAKE)),
        None,
        None,
    )))
}

/// Polls until the run ends, at most 10 s.
fn wait_end(run: &mut RunControl) -> RunEvent {
    let start = Instant::now();
    loop {
        let state = run.poll().clone();
        if state != RunEvent::Running {
            return state;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "run did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// C1: fields exactly as in the input; `"fraction":null` accepted.
#[test]
fn parses_events() {
    let start = event(START);
    assert_eq!(start.kind, EventKind::Start);
    assert_eq!(start.fraction, Some(0.0));
    assert_eq!(start.t, Some(0.0));
    assert_eq!(start.status, None);
    assert_eq!(
        start.patterns,
        Patterns {
            status: Some("searching".to_string()),
            period_s: None,
            hits: Some(0),
            misses: Some(0),
        }
    );
    let middle = event(&progress_line("0.5"));
    assert_eq!(middle.kind, EventKind::Progress);
    assert_eq!(middle.fraction, Some(0.5));
    assert_eq!(middle.t, Some(0.001));
    assert_eq!(middle.patterns.status.as_deref(), Some("settled"));
    assert_eq!(middle.patterns.period_s, Some(0.001));
    assert_eq!(middle.patterns.hits, Some(10));
    assert_eq!(middle.patterns.misses, Some(2));
    let done = event(DONE);
    assert_eq!(done.kind, EventKind::Done);
    assert_eq!(done.fraction, Some(1.0));
    assert_eq!(done.t, Some(0.002));
    assert_eq!(done.status.as_deref(), Some("ok"));
    assert_eq!(done.patterns.period_s, Some(1e-05));
    assert_eq!(event(&progress_line("null")).fraction, None);
    let error = event(r#"{"event":"done","status":"error","fraction":0.4,"t":0.1}"#);
    assert_eq!(error.status.as_deref(), Some("error"));
}

/// C2: an unknown field is ignored; an unknown event is skipped.
#[test]
fn ignores_unknown_fields() {
    let line = progress_line("0.25").replacen("{", r#"{"new_field":[1,2],"#, 1);
    let parsed = event(&line);
    assert_eq!(parsed.fraction, Some(0.25));
    assert_eq!(parsed.patterns.hits, Some(10));
    assert_eq!(
        parse_line(r#"{"schema":1,"event":"pause","fraction":0.9}"#),
        StderrLine::Skipped
    );
    let mut progress = Progress::new();
    progress.feed(r#"{"schema":1,"event":"pause","fraction":0.9}"#);
    assert_eq!(progress.fraction(), None);
    assert_eq!(progress.problems(), 0);
}

/// C2: `"fraction":"half"` is a problem line, no panic, the bar stays.
#[test]
fn rejects_wrong_types() {
    for (line, field) in [
        (progress_line("\"half\""), "fraction"),
        (r#"{"event":7}"#.to_string(), "event"),
        (r#"{"event":"progress","t":"x"}"#.to_string(), "t"),
        (
            r#"{"event":"progress","patterns":{"cache":{"hits":-1}}}"#.to_string(),
            "patterns.cache.hits",
        ),
        (
            r#"{"event":"progress","patterns":{"period_s":"1 ms"}}"#.to_string(),
            "patterns.period_s",
        ),
        (
            r#"{"event":"progress","patterns":3}"#.to_string(),
            "patterns",
        ),
    ] {
        let note = format!("progress: line dropped, field '{field}' has a wrong type");
        assert_eq!(
            parse_line(&line),
            StderrLine::Problem(note.clone()),
            "{line}"
        );
        let mut progress = Progress::new();
        progress.feed(&progress_line("0.25"));
        progress.feed(&line);
        assert_eq!(progress.fraction(), Some(0.25));
        assert_eq!(progress.problems(), 1);
        assert_eq!(progress.log(), [note]);
    }
}

/// C4: text and other JSON lines are log text; the state does not change.
#[test]
fn plain_lines_kept_as_log() {
    let mut progress = Progress::new();
    progress.feed(&progress_line("0.25"));
    let before = progress.clone();
    for line in ["warning: x", "{broken json", r#"{"no_event":1}"#, "[1,2]"] {
        assert_eq!(parse_line(line), StderrLine::Text(line.to_string()));
        progress.feed(line);
    }
    assert_eq!(
        progress.log(),
        ["warning: x", "{broken json", r#"{"no_event":1}"#, "[1,2]"]
    );
    assert_eq!(progress.problems(), 0);
    assert_eq!(progress.fraction(), before.fraction());
    assert_eq!(progress.pattern_text(), before.pattern_text());
    assert_eq!(progress.events(), 1);
}

/// C7 and C8: the bar never goes back and never above 100 %.
#[test]
fn monotonic_and_range() {
    let mut progress = Progress::new();
    for (fraction, bar) in [("0.1", 0.1), ("0.5", 0.5), ("1.0", 1.0)] {
        progress.feed(&progress_line(fraction));
        assert_eq!(progress.fraction(), Some(bar));
    }
    assert_eq!(progress.percent_text(), "100 %");
    assert_eq!(progress.problems(), 0);

    let mut progress = Progress::new();
    for fraction in ["0.5", "0.3", "null", "1.7", "-0.1"] {
        progress.feed(&progress_line(fraction));
        assert_eq!(progress.fraction(), Some(0.5), "after {fraction}");
    }
    assert_eq!(progress.percent_text(), "50 %");
    assert_eq!(progress.problems(), 2);
    assert_eq!(
        progress.log(),
        [
            "progress: line dropped, fraction 1.7 is outside 0 to 1",
            "progress: line dropped, fraction -0.1 is outside 0 to 1",
        ]
    );
}

/// Texts of the panel; missing pattern and cache fields are `-`.
#[test]
fn panel_texts() {
    let mut progress = Progress::new();
    assert_eq!(progress.percent_text(), WAITING);
    assert_eq!(progress.fraction(), None);
    progress.feed(&progress_line("0.25"));
    assert_eq!(progress.percent_text(), "25 %");
    assert_eq!(progress.pattern_text(), "Pattern: settled, period 0.001 s");
    assert_eq!(progress.cache_text(), "Cache: 10 hits, 2 misses");
    progress.feed(r#"{"event":"progress","fraction":0.3}"#);
    assert_eq!(progress.percent_text(), "30 %");
    assert_eq!(progress.pattern_text(), "Pattern: -, period - s");
    assert_eq!(progress.cache_text(), "Cache: - hits, - misses");
    progress.feed(START);
    assert_eq!(progress.pattern_text(), "Pattern: searching, period - s");
    assert_eq!(progress.cache_text(), "Cache: 0 hits, 0 misses");
}

/// C14: a line over 64 KiB is dropped with a note; the run goes on.
#[test]
fn long_line() {
    let long = "x".repeat(70 * 1024);
    let f = Folder::new();
    let case = f.progress_case(
        0,
        0,
        &[
            START.to_string(),
            long,
            progress_line("0.5"),
            DONE.to_string(),
        ],
    );
    let mut run = fake_control();
    run.run(&case, &f.results());
    assert!(matches!(wait_end(&mut run), RunEvent::Finished { .. }));
    let progress = run.progress();
    assert_eq!(progress.problems(), 1);
    assert_eq!(
        progress.log(),
        ["progress: line of 71680 bytes dropped (limit 64 KiB)"]
    );
    assert_eq!(progress.events(), 3);
    assert_eq!(progress.done_status(), Some("ok"));
    assert_eq!(progress.fraction(), Some(1.0));

    // Limit: 64 KiB is kept, one byte more is dropped; the next line is read.
    let text = format!(
        "{}\n{}\nlast",
        "a".repeat(LINE_LIMIT),
        "b".repeat(LINE_LIMIT + 1)
    );
    let mut lines = Vec::new();
    read_lines(Cursor::new(text), LINE_LIMIT, |line| lines.push(line));
    assert_eq!(
        lines,
        [
            RawLine::Line("a".repeat(LINE_LIMIT)),
            RawLine::TooLong(LINE_LIMIT + 1),
            RawLine::Line("last".to_string()),
        ]
    );
}

/// C9: an engine without `--progress` gives the exact `STU040` text, no retry.
#[test]
fn old_engine() {
    let f = Folder::new();
    let case = f.case("fail 2 lohuwika: error: unknown option '--progress=json'");
    let mut run = fake_control();
    run.run(&case, &f.results());
    let state = wait_end(&mut run);
    assert_eq!(
        state,
        RunEvent::Failed {
            error: Error::ProgressUnsupported
        }
    );
    assert_eq!(Error::ProgressUnsupported.code(), "STU040");
    assert_eq!(
        Error::ProgressUnsupported.to_string(),
        "this LoHuWiKa engine does not support progress output. Update LoHuWiKa to a version that supports --progress=json"
    );
    std::thread::sleep(Duration::from_millis(200));
    run.poll();
    assert_eq!(f.calls().len(), 1, "no second start");
    assert_eq!(run.progress().fraction(), None);

    // Another unknown option is no STU040.
    let f = Folder::new();
    let case = f.case("fail 2 lohuwika: error: unknown option '--bogus'");
    let mut run = fake_control();
    run.run(&case, &f.results());
    assert_eq!(
        wait_end(&mut run),
        RunEvent::Failed {
            error: Error::RunFailed {
                line: "lohuwika: error: unknown option '--bogus'".to_string()
            }
        }
    );
}

/// C15: an engine with the option gives no `STU040`: `Running`, then `Finished`.
/// TC-043-3: `Running` is the state `run` sets, not the first `poll`; the
/// 100 ms fake can end before that `poll` on a busy machine.
#[test]
fn new_engine_no_error() {
    let f = Folder::new();
    let case = f.progress_case(0, 100, &[START.to_string(), DONE.to_string()]);
    let mut run = fake_control();
    run.run(&case, &f.results());
    assert_eq!(run.error(), None);
    assert_eq!(run.state(), &RunEvent::Running);
    assert!(matches!(wait_end(&mut run), RunEvent::Finished { .. }));
    assert_eq!(run.error(), None);
    assert_eq!(run.progress().problems(), 0);
    assert_eq!(run.progress().events(), 2);
}

/// Polls until the bar shows `fraction`, at most 10 s.
fn wait_fraction(run: &mut RunControl, fraction: f64) {
    let start = Instant::now();
    while run.progress().fraction() != Some(fraction) {
        assert!(start.elapsed() < Duration::from_secs(10), "no {fraction}");
        run.poll();
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// C12: `Finished` shows 100 %, `Stopped` keeps the last value.
#[test]
fn end_states() {
    // Finished without a `done` line at 1.0 still shows 100 %.
    let f = Folder::new();
    let case = f.progress_case(0, 0, &[progress_line("0.6")]);
    let mut run = fake_control();
    run.run(&case, &f.results());
    assert!(matches!(wait_end(&mut run), RunEvent::Finished { .. }));
    assert_eq!(run.progress().fraction(), Some(1.0));
    assert_eq!(run.progress().percent_text(), "100 %");

    let f = Folder::new();
    let lines: Vec<String> = std::iter::once(progress_line("0.3"))
        .chain(std::iter::repeat_n(progress_line("null"), 50))
        .collect();
    let case = f.progress_case(0, 200, &lines);
    let mut run = fake_control();
    run.run(&case, &f.results());
    wait_fraction(&mut run, 0.3);
    run.stop();
    assert_eq!(wait_end(&mut run), RunEvent::Stopped);
    assert_eq!(run.progress().fraction(), Some(0.3));
    assert_eq!(run.progress().percent_text(), "30 %");

    // A new run starts again at "waiting".
    let f = Folder::new();
    let case = f.progress_case(0, 300, &[START.to_string()]);
    run.run(&case, &f.results());
    assert_eq!(run.progress().fraction(), None);
    assert_eq!(run.progress().percent_text(), WAITING);
    wait_end(&mut run);
}

/// C16: a failed run keeps its last value, never 100 %.
#[test]
fn failed_not_hundred() {
    let f = Folder::new();
    let lines = [
        START.to_string(),
        progress_line("0.2"),
        progress_line("0.4"),
        "lohuwika: error E0101: singular matrix".to_string(),
        r#"{"schema":1,"event":"done","status":"error","exit_code":2,"code":"E0101","message":"singular matrix","fraction":0.4,"t":0.0008}"#.to_string(),
    ];
    let case = f.progress_case(2, 0, &lines);
    let mut run = fake_control();
    run.run(&case, &f.results());
    let mut seen = Vec::new();
    let state = loop {
        let state = run.poll().clone();
        seen.push(run.progress().fraction());
        if state != RunEvent::Running {
            break state;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(
        state,
        RunEvent::Failed {
            error: Error::RunFailed {
                line: "lohuwika: error E0101: singular matrix".to_string()
            }
        }
    );
    assert_eq!(run.progress().fraction(), Some(0.4));
    assert_eq!(run.progress().percent_text(), "40 %");
    assert_eq!(run.progress().done_status(), Some("error"));
    assert!(!seen.contains(&Some(1.0)), "{seen:?}");
    // Progress lines are not in the text of standard error.
    assert_eq!(run.stderr(), "lohuwika: error E0101: singular matrix\n");
}

/// C10: the real engine: first `start`, last `done` with `ok`, 100 %, no problem.
#[test]
#[ignore = "needs the lohuwika program in LOHUWIKA_BIN"]
fn needs_engine_progress() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let dir = tempfile::tempdir().unwrap();
    let case = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/rc.cir");
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(&engine)), None, None);
    runner
        .start(RunRequest {
            case: case.clone(),
            results_dir: dir.path().to_path_buf(),
        })
        .unwrap();
    let mut lines = Vec::new();
    let start = Instant::now();
    let end = loop {
        let state = runner.poll();
        lines.extend(runner.take_lines());
        if state != RunEvent::Running {
            break state;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "run did not end");
        std::thread::sleep(Duration::from_millis(10));
    };
    lines.extend(runner.take_lines());
    assert!(matches!(end, RunEvent::Finished { .. }), "{end:?}");
    let events: Vec<&ProgressEvent> = lines
        .iter()
        .filter_map(|line| match line {
            StderrLine::Event(event) => Some(event),
            _ => None,
        })
        .collect();
    assert_eq!(events.first().map(|e| e.kind), Some(EventKind::Start));
    assert_eq!(events.last().map(|e| e.kind), Some(EventKind::Done));
    assert_eq!(events.last().and_then(|e| e.status.as_deref()), Some("ok"));
    assert!(
        !lines.iter().any(|l| matches!(l, StderrLine::Problem(_))),
        "{lines:?}"
    );

    let mut run = RunControl::new(Box::new(CliRunner::with_lookup(
        Some(PathBuf::from(engine)),
        None,
        None,
    )));
    run.run(&case, dir.path());
    assert!(matches!(wait_end(&mut run), RunEvent::Finished { .. }));
    assert_eq!(run.progress().fraction(), Some(1.0));
    assert_eq!(run.progress().percent_text(), "100 %");
    assert_eq!(run.progress().problems(), 0);
    assert_eq!(run.progress().done_status(), Some("ok"));
    assert_eq!(run.progress().pattern_text(), "Pattern: off, period - s");
    assert_eq!(run.progress().cache_text(), "Cache: 0 hits, 0 misses");
}
