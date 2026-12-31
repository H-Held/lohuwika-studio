// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#012: live edit. The clock of most tests is a number, the session
//! an in-process fake; process handling uses the helper `fake-engine`
//! (`session`); the real `lohuwika session` in the ignored test.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use studio_core::{
    CliSessionLink, EditParam, EditSession, EditStatus, Error, LiveEnd, MAX_VALUES, SessionLink,
    edit_params,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

/// What the fake session got and how it answers.
#[derive(Default)]
struct Calls {
    /// `method` and `params` of every request.
    asked: Vec<(String, Value)>,
    answers: Vec<String>,
    /// Error answer for the next request of a method.
    fail: Option<(&'static str, i64, &'static str)>,
    /// Requests stay without an answer.
    deaf: bool,
    /// Samples a `get` gives; one at the reached time if 0.
    samples: usize,
    time: f64,
    running: bool,
}

#[derive(Clone, Default)]
struct FakeLink(Arc<Mutex<Calls>>);

impl SessionLink for FakeLink {
    fn start(&mut self) -> Result<(), Error> {
        self.0.lock().unwrap().running = true;
        Ok(())
    }

    fn send(&mut self, line: &str) {
        let ask: Value = serde_json::from_str(line).unwrap();
        assert_eq!(ask["jsonrpc"], "2.0");
        let mut calls = self.0.lock().unwrap();
        let method = ask["method"].as_str().unwrap().to_string();
        calls.asked.push((method.clone(), ask["params"].clone()));
        if calls.deaf {
            return;
        }
        if let Some((_, code, message)) = calls.fail.take_if(|(m, _, _)| *m == method) {
            if method == "advance" {
                // The part of the step before the failure.
                calls.time += 0.005;
            }
            let error = json!({"code": code, "message": message});
            let answer = json!({"jsonrpc": "2.0", "id": ask["id"], "error": error});
            calls.answers.push(answer.to_string());
            return;
        }
        let result = match method.as_str() {
            "load" => json!({"time": 0.0, "signals": ["v(a)"], "warnings": ["careful"]}),
            "advance" => {
                let until = ask["params"]["until"].as_f64().unwrap();
                assert!(until > calls.time, "backwards: {until}");
                calls.time = until;
                json!({"time": until, "done": true, "notices": []})
            }
            "get" => {
                let from = ask["params"]["from"].as_f64().unwrap();
                let n = calls.samples.max(1);
                // Ends exactly at the time reached.
                let part = |k: usize| calls.time - (calls.time - from) * (n - k) as f64 / n as f64;
                // As the real one: the sample at `from` again.
                let time: Vec<f64> = (0..=n).map(part).collect();
                json!({"time": time, "signals": {"v(a)": time}})
            }
            _ => json!({"time": calls.time}),
        };
        let progress = json!({"jsonrpc": "2.0", "method": "progress", "params": {"id": 1}});
        calls.answers.push(progress.to_string());
        let answer = json!({"jsonrpc": "2.0", "id": ask["id"], "result": result});
        calls.answers.push(answer.to_string());
    }

    fn lines(&mut self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().answers)
    }

    fn poll(&mut self) -> Option<LiveEnd> {
        None
    }

    fn stop(&mut self) {
        self.0.lock().unwrap().running = false;
    }
}

/// A session on a fake with a clock of its own.
struct Bench {
    session: EditSession,
    calls: Arc<Mutex<Calls>>,
    now: Instant,
}

impl Bench {
    fn new() -> Self {
        let link = FakeLink::default();
        Self {
            calls: Arc::clone(&link.0),
            session: EditSession::new(Box::new(link)),
            now: Instant::now(),
        }
    }

    /// Started and loaded, with a slider for `R1 = 1k`.
    fn running() -> Self {
        let mut bench = Self::new();
        bench.session.add_slider(r1());
        bench.session.start(Path::new("a.cir"));
        bench.session.poll(bench.now);
        assert_eq!(bench.session.status(), &EditStatus::Running);
        bench
    }

    /// Frames 16 ms apart.
    fn run(&mut self, time: Duration) {
        let end = self.now + time;
        while self.now < end {
            self.now += Duration::from_millis(16);
            self.session.poll(self.now);
        }
    }

    fn count(&self, method: &str) -> usize {
        let calls = self.calls.lock().unwrap();
        calls.asked.iter().filter(|(m, _)| m == method).count()
    }

    fn last(&self, method: &str) -> Value {
        let calls = self.calls.lock().unwrap();
        let mut all = calls.asked.iter().rev();
        all.find(|(m, _)| m == method).unwrap().1.clone()
    }

    fn fail(&self, method: &'static str, code: i64, message: &'static str) {
        self.calls.lock().unwrap().fail = Some((method, code, message));
    }
}

fn r1() -> EditParam {
    EditParam {
        element: "R1".to_string(),
        key: "r",
        value: 1000.0,
    }
}

const SECOND: Duration = Duration::from_secs(1);

/// C1 (R1): `load` of the case, then `advance` again and again, no step
/// longer than the set one; the samples come once each.
#[test]
fn start_loads_then_advances_in_steps() {
    let mut bench = Bench::running();
    bench.session.set_speed(1.0);
    bench.run(SECOND);
    let calls = bench.calls.lock().unwrap();
    assert_eq!(
        calls.asked[0],
        ("load".to_string(), json!({"netlist": "a.cir"}))
    );
    let untils: Vec<f64> = calls
        .asked
        .iter()
        .filter(|(m, _)| m == "advance")
        .map(|(_, p)| p["until"].as_f64().unwrap())
        .collect();
    assert!(untils.len() >= 90, "{}", untils.len());
    let mut before = 0.0;
    for until in &untils {
        assert!(*until > before && until - before <= 0.01 + 1e-12);
        before = *until;
    }
    drop(calls);
    assert_eq!(bench.session.notes(), ["careful"]);
    let wave = bench.session.waveform();
    assert!(wave.time.len() > 5);
    assert!(wave.time.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(wave.signals[0].name, "v(a)");
    assert_eq!(wave.signals[0].values, wave.time);
}

/// C2 (R2): one `set_param` with the number per released slider.
#[test]
fn slider_value_is_sent_once() {
    let mut bench = Bench::running();
    bench.session.sliders_mut()[0].shown = 1500.0;
    bench.run(SECOND);
    assert_eq!(bench.count("set_param"), 0, "not released yet");
    bench.session.sliders_mut()[0].shown = 2000.0;
    bench.session.commit(0);
    bench.run(SECOND);
    assert_eq!(bench.count("set_param"), 1);
    assert_eq!(
        bench.last("set_param"),
        json!({"element": "R1", "key": "r", "value": 2000.0})
    );
    assert_eq!(
        bench.session.sliders()[0].value.to_bits(),
        2000f64.to_bits()
    );
    // No slider there: nothing.
    bench.session.commit(7);
    assert_eq!(bench.count("set_param"), 1);
}

/// R2: a value changed before the start is sent after `load`; an unchanged
/// one is not.
#[test]
fn values_from_before_the_start_are_used() {
    let mut bench = Bench::new();
    bench.session.add_slider(r1());
    bench.session.add_slider(EditParam {
        element: "C1".to_string(),
        ..r1()
    });
    bench.session.add_slider(r1());
    assert_eq!(bench.session.sliders().len(), 2, "R1 only once");
    bench.session.sliders_mut()[0].shown = 3000.0;
    bench.session.commit(0);
    assert_eq!(bench.count("set_param"), 0);
    bench.session.start(Path::new("a.cir"));
    bench.session.poll(bench.now);
    assert_eq!(bench.count("set_param"), 1);
    assert_eq!(bench.last("set_param")["value"], 3000.0);
}

/// studio#063: elements of a netlist read again.
#[test]
fn sliders_follow_a_changed_netlist() {
    let param = |element: &str, value: f64| EditParam {
        element: element.to_string(),
        value,
        ..r1()
    };
    let mut bench = Bench::new();
    for element in ["R1", "R2", "R3", "R4"] {
        bench.session.add_slider(param(element, 1000.0));
    }
    // R2 is moved, R4 is moved to the later value of the netlist.
    for (at, value) in [(1, 3000.0), (3, 2000.0)] {
        bench.session.sliders_mut()[at].shown = value;
        bench.session.commit(at);
    }
    bench.session.sliders_mut()[2].max = 5000.0;
    let kept = bench.session.sliders()[2].clone();
    bench.session.follow_netlist(&[
        param("r1", 2000.0),
        param("R2", 2000.0),
        param("R3", 1000.0),
        param("R4", 2000.0),
    ]);
    let sliders = bench.session.sliders();
    let values: Vec<f64> = sliders.iter().map(|s| s.value).collect();
    assert_eq!(values, [2000.0, 3000.0, 1000.0, 2000.0]);
    let shown: Vec<f64> = sliders.iter().map(|s| s.shown).collect();
    assert_eq!(shown, values);
    assert_eq!((sliders[0].min, sliders[0].max), (200.0, 20_000.0));
    assert_eq!(sliders[2], kept);
    bench.session.start(Path::new("a.cir"));
    bench.session.poll(bench.now);
    assert_eq!(bench.count("set_param"), 1, "only R2 differs");
    assert_eq!(bench.last("set_param")["element"], "R2");
    assert_eq!(bench.last("set_param")["value"], 3000.0);
}

/// studio#063: a slider without its element goes.
#[test]
fn slider_without_its_element_goes() {
    let mut bench = Bench::new();
    bench.session.add_slider(r1());
    bench.session.add_slider(EditParam {
        element: "V1".to_string(),
        key: "dc",
        value: 5.0,
    });
    // Same name, other value: not the source V1.
    let left = EditParam {
        element: "V1".to_string(),
        ..r1()
    };
    bench.session.follow_netlist(&[left, r1()]);
    let names: Vec<String> = bench.session.sliders().iter().map(|s| s.name()).collect();
    assert_eq!(names, ["R1 r"]);
}

/// C3 (R3): the simulated time follows the clock at every speed, ±10 %.
#[test]
fn simulated_time_follows_the_speed() {
    for speed in studio_core::SPEEDS {
        let mut bench = Bench::running();
        bench.session.set_speed(speed);
        bench.run(SECOND);
        let begin = bench.session.time();
        bench.run(SECOND * 3);
        let per_second = (bench.session.time() - begin) / 3.0;
        assert!(
            (per_second / speed - 1.0).abs() < 0.1,
            "{speed}: {per_second}"
        );
    }
    let mut bench = Bench::running();
    bench.session.set_speed(0.0);
    bench.session.set_speed(f64::NAN);
    assert_eq!(bench.session.speed().to_bits(), 0.01f64.to_bits());
}

/// R3: an engine that does not keep up gets no growing queue.
#[test]
fn slow_engine_gets_no_growing_queue() {
    let mut bench = Bench::running();
    bench.session.set_speed(1.0);
    bench.calls.lock().unwrap().deaf = true;
    bench.run(SECOND);
    let asked = bench.count("advance");
    assert!((1..=30).contains(&asked), "{asked}");
    bench.run(SECOND * 5);
    assert_eq!(bench.count("advance"), asked);
}

/// C9 (R3): no `advance` in a pause of 2 s; the pause is not caught up.
#[test]
fn pause_sends_nothing() {
    let mut bench = Bench::running();
    bench.run(SECOND);
    bench.session.pause();
    assert_eq!(bench.session.status(), &EditStatus::Paused);
    bench.run(Duration::from_millis(50));
    let (asked, time) = (bench.count("advance"), bench.session.time());
    bench.run(SECOND * 2);
    assert_eq!(bench.count("advance"), asked);
    // The curve reaches the last time.
    let last = *bench.session.waveform().time.last().unwrap();
    assert!((last - time).abs() < 1e-12, "{last} {time}");
    bench.session.resume();
    bench.run(SECOND);
    let grown = bench.session.time() - time;
    assert!((0.009..0.011).contains(&grown), "{grown}");
}

/// C5 (R2): the session refuses a value: STU110, paused, the values stay.
#[test]
fn refused_value_pauses_and_keeps_the_values() {
    let mut bench = Bench::running();
    bench.run(SECOND);
    bench.fail("set_param", -32003, "E1112: R1.r must be > 0");
    bench.session.sliders_mut()[0].shown = 0.0;
    bench.session.commit(0);
    bench.run(Duration::from_millis(50));
    let error = bench.session.error().unwrap();
    assert_eq!(error.code(), "STU110");
    assert_eq!(
        error.to_string(),
        "live session error: E1112: R1.r must be > 0"
    );
    assert_eq!(bench.session.status(), &EditStatus::Paused);
    let slider = &bench.session.sliders()[0];
    assert_eq!((slider.value, slider.shown), (1000.0, 1000.0));
    let asked = bench.count("advance");
    bench.run(SECOND);
    assert_eq!(bench.count("advance"), asked);
    bench.session.resume();
    assert_eq!(bench.session.error(), None);
    bench.run(SECOND);
    assert!(bench.count("advance") > asked);
}

/// R1: a netlist that cannot be loaded: STU110, no process left.
#[test]
fn failed_load_ends_the_session() {
    let mut bench = Bench::new();
    bench.fail("load", -32006, "E1115: cannot load 'a.cir': E0001");
    bench.session.start(Path::new("a.cir"));
    bench.run(SECOND);
    assert_eq!(bench.session.status(), &EditStatus::Failed);
    assert_eq!(
        bench.session.error().unwrap().to_string(),
        "live session error: E1115: cannot load 'a.cir': E0001"
    );
    assert!(!bench.calls.lock().unwrap().running);
    assert_eq!(bench.count("advance"), 0);
}

/// Edge: after a failed step the run may be further than its last answer:
/// the samples say how far, and the next step starts there.
#[test]
fn failed_step_goes_on_from_the_last_sample() {
    let mut bench = Bench::running();
    bench.run(SECOND);
    bench.fail("advance", -32007, "E0350: no convergence");
    let before = bench.session.time();
    bench.run(SECOND);
    let reached = bench.calls.lock().unwrap().time;
    assert!(reached >= before + 0.005);
    assert_eq!(bench.session.status(), &EditStatus::Paused);
    assert!((bench.session.time() - reached).abs() < 1e-12);
    // The fake panics when an `advance` goes backwards.
    bench.session.resume();
    bench.run(SECOND);
    assert!(bench.session.time() > reached);
    assert_eq!(bench.session.error(), None);
}

/// C8 (R1): a step below 1 ms is refused.
#[test]
fn step_below_1_ms_is_refused() {
    let mut bench = Bench::new();
    for bad in [0.0, -1.0, 0.000_9, f64::NAN, f64::INFINITY] {
        assert!(!bench.session.set_step(bad), "{bad}");
    }
    assert_eq!(bench.session.step().to_bits(), 0.01f64.to_bits());
    assert!(bench.session.set_step(0.001));
    assert_eq!(bench.session.step().to_bits(), 0.001f64.to_bits());
}

/// Edge: a long run keeps the newest samples only.
#[test]
fn oldest_samples_go_first() {
    let mut bench = Bench::running();
    bench.calls.lock().unwrap().samples = MAX_VALUES / 4;
    bench.run(SECOND);
    let wave = bench.session.waveform();
    assert!(wave.time.len() <= MAX_VALUES);
    assert!(wave.time.len() >= MAX_VALUES / 2);
    assert!(wave.time[0] > 0.0);
    assert!(wave.time.windows(2).all(|w| w[0] < w[1]));
}

fn cli_session(program: &Path) -> EditSession {
    let link = CliSessionLink::with_lookup(Some(program.to_path_buf()), None, None);
    EditSession::new(Box::new(link))
}

/// Polls with the real clock until `done`; fails after 10 s.
fn wait(session: &mut EditSession, done: impl Fn(&EditSession) -> bool) {
    let start = Instant::now();
    while !done(session) {
        assert!(start.elapsed() < Duration::from_secs(10), "too long");
        session.poll(Instant::now());
        sleep(Duration::from_millis(5));
    }
}

fn fake_case(dir: &Path, first: &str) -> PathBuf {
    let case = dir.join("a.cir");
    fs::write(&case, format!("{first}\n")).unwrap();
    case
}

/// C4 (R4): Stop ends the process within 1 s, also while it calculates and
/// reads nothing.
#[test]
fn stop_ends_the_process_within_1_s() {
    let dir = tempfile::tempdir().unwrap();
    let case = fake_case(dir.path(), "session hang");
    let mut session = cli_session(Path::new(FAKE));
    session.start(&case);
    wait(&mut session, |s| s.status() == &EditStatus::Running);
    for _ in 0..20 {
        session.poll(Instant::now());
        sleep(Duration::from_millis(5));
    }
    let start = Instant::now();
    session.stop();
    // `stop` waits for the end of the process.
    assert!(start.elapsed() < SECOND, "{:?}", start.elapsed());
    assert_eq!(session.status(), &EditStatus::Stopped);
    assert_eq!(session.error(), None);
    // A new run is possible at once.
    fake_case(dir.path(), "session ok");
    session.start(&case);
    wait(&mut session, |s| s.time() > 0.0 && !s.waveform().is_empty());
}

/// C7 (R4): the process ends by itself: STU111 with its exit code.
#[test]
fn process_that_ends_is_stu111() {
    let dir = tempfile::tempdir().unwrap();
    let case = fake_case(dir.path(), "session exit 1");
    let mut session = cli_session(Path::new(FAKE));
    session.start(&case);
    wait(&mut session, |s| !s.is_active());
    assert_eq!(session.status(), &EditStatus::Failed);
    let error = session.error().unwrap();
    assert_eq!(error.code(), "STU111");
    assert_eq!(error.to_string(), "live session ended (exit 1)");
    assert_eq!(session.last_words(), Some("fake session failed"));
    assert_eq!(session.repaint_after(), None);
}

/// R1: no program there.
#[test]
fn missing_program_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = cli_session(&dir.path().join("none"));
    session.start(Path::new("a.cir"));
    assert_eq!(session.status(), &EditStatus::Failed);
    assert_eq!(session.error().unwrap().code(), "STU033");
}

/// The elements with a slider and their values.
#[test]
fn elements_of_a_netlist() {
    let netlist = "R9 title 1 1k\n\
        V1 in 0 5 ; supply\n\
        v2 a 0 DC -3.3 AC 1\n\
        V3 b 0 pulse(0 1 0)\n\
        V4 b 0 DC 1 sin(0 1 1k)\n\
        * R0 a b 1\n\
        R1 in out 4.7k\n\
        R2 in out\n+ 1Meg\n\
        R3 in out {rx}\n\
        R4 a b 0\n\
        R5 a b 1mil\n\
        C1 out 0 100nF ic=0\n\
        L1 a b 10uH\n\
        I1 a b 2m\n\
        R6 a b 1e3\n\
        R7 a b 5%\n\
        D1 a b 1N4148\n\
        .subckt s a b\nR1 a b 7\n.ends\n\
        X1 a b s\n\
        R8 a b 1.5\n\
        .end\nR10 a b 1\n";
    let found: Vec<String> = edit_params(netlist)
        .iter()
        .map(|p| format!("{} {} {:e}", p.element, p.key, p.value))
        .collect();
    assert_eq!(
        found,
        [
            "V1 dc 5e0",
            "v2 dc -3.3e0",
            "R1 r 4.7e3",
            "R2 r 1e6",
            "C1 c 1e-7",
            "L1 l 1e-5",
            "I1 dc 2e-3",
            "R6 r 1e3",
            "R8 r 1.5e0",
        ]
    );
    for text in ["", "title", "t\n+ 1k", "t\nR1", "t\nR1 a b µ"] {
        assert_eq!(edit_params(text), [], "{text}");
    }
}

/// C6 (R2) with the real `lohuwika session`: RC low-pass at 1 V, R1 from 1k
/// to 2k at 5 ms: the capacitor goes on with 2 ms instead of 1 ms.
#[test]
#[ignore = "needs LOHUWIKA_BIN (LoHuWiKa with session, LoHuWiKa#074)"]
fn needs_engine_live_edit() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("rc.cir");
    let netlist = "RC\nV1 in 0 1\nR1 in out 1k\nC1 out 0 1u\n.tran 10u 5m uic\n.end\n";
    fs::write(&case, netlist).unwrap();
    let mut session = cli_session(Path::new(&engine));
    let [_, r1, _] = edit_params(netlist).try_into().unwrap();
    session.add_slider(r1);
    session.start(&case);
    wait(&mut session, |s| s.status() == &EditStatus::Running);
    // Own clock: exactly 5 ms at 10 ms per second.
    let mut now = Instant::now();
    session.poll(now);
    now += Duration::from_millis(500);
    session.set_step(0.005);
    // The lag limit allows one step: 5 ms.
    session.poll(now);
    session.pause();
    wait(&mut session, |s| s.time() > 0.0);
    assert!((session.time() - 0.005).abs() < 1e-9, "{}", session.time());
    session.sliders_mut()[0].shown = 2000.0;
    session.commit(0);
    session.resume();
    wait(&mut session, |s| s.time() > 0.009);
    session.pause();
    wait(&mut session, |s| {
        s.waveform().time.last().is_some_and(|t| *t >= s.time())
    });
    assert_eq!(session.error(), None);
    let wave = session.waveform();
    let out = wave
        .signals
        .iter()
        .position(|s| s.name == "v(out)")
        .unwrap();
    let at_5ms = 1.0 - (-5f64).exp();
    for t in [0.001, 0.003, 0.005, 0.006, 0.0085] {
        let k = wave.nearest(t).unwrap();
        let (t, v) = (wave.time[k], wave.signals[out].values[k]);
        let expected = if t <= 0.005 {
            1.0 - (-t / 0.001).exp()
        } else {
            1.0 - (1.0 - at_5ms) * (-(t - 0.005) / 0.002).exp()
        };
        assert!((v - expected).abs() < 1e-3, "{t}: {v} {expected}");
    }
    // The charge current halves with the resistor: the clear sign of the new value.
    let current = wave.signals.iter().position(|s| s.name == "i(v1)").unwrap();
    let at = |t: f64| {
        let k = wave.time.partition_point(|x| *x < t);
        wave.signals[current].values[k].abs()
    };
    let ratio = at(0.005 + 2e-5) / at(0.005 - 2e-5);
    assert!((ratio - 0.5).abs() < 0.05, "{ratio}");
    // A value the engine refuses.
    session.sliders_mut()[0].shown = 0.0;
    session.commit(0);
    wait(&mut session, |s| s.error().is_some());
    assert_eq!(
        session.error().unwrap().to_string(),
        "live session error: E1112: R1.r must be > 0"
    );
    let start = Instant::now();
    session.stop();
    assert!(start.elapsed() < SECOND);
}
