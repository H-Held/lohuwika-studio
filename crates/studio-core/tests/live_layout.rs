// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! studio#041: the lines of `lohuwika live`. `data/live/layout.jsonl` is a
//! recorded stream of the real program (LoHuWiKa#113) with the board, config
//! and netlist next to it: C1 moved from 1.5 mm to 4.5 mm from its IC (state
//! 1), half a file (state 2), the first board again (state 3).

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use studio_core::{
    CliLiveEngine, HIGHLIGHT_TIME, LayoutChange, LayoutCheck, LiveSession, LiveState, LiveStatus,
};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/live")
        .join(name)
}

fn recorded() -> Vec<String> {
    let text = fs::read_to_string(data("layout.jsonl")).unwrap();
    text.lines().map(str::to_string).collect()
}

/// State after the recorded lines before the first one with `stop`.
fn state_before(stop: &str) -> LiveState {
    let mut state = LiveState::default();
    for line in recorded().iter().take_while(|l| !l.contains(stop)) {
        state.apply(line);
    }
    state
}

fn row<'a>(state: &'a LiveState, check: &str) -> &'a LayoutCheck {
    let rows = &state.summary().layout;
    rows.iter().find(|r| r.check == check).unwrap()
}

fn change(name: &str, key: &str, before: &str, after: &str, trend: &str) -> LayoutChange {
    LayoutChange {
        name: name.to_string(),
        key: key.to_string(),
        before: before.to_string(),
        after: after.to_string(),
        trend: trend.to_string(),
    }
}

/// C1, C3 (R1, R2): the moved part is in the table with its values, and the
/// runs are the ones of the same state.
#[test]
fn moved_part_changes_the_table() {
    let first = state_before(r#""board_rev":1"#);
    let decoupling = row(&first, "decoupling");
    assert_eq!(decoupling.summary, "bad 0  findings 0  good 1  ok 0");
    assert_eq!(decoupling.changed, []);

    let state = state_before(r#""board_rev":2"#);
    let decoupling = row(&state, "decoupling");
    assert_eq!(decoupling.summary, "bad 0  findings 0  good 0  ok 1");
    assert_eq!(decoupling.board_rev, Some(1));
    assert_eq!(decoupling.changed.len(), 8);
    assert_eq!(
        decoupling.changed[0],
        change("C1:U1", "distance_mm", "1.5", "4.5", "worse")
    );
    assert_eq!(
        decoupling.changed[4],
        change("C1:U1", "rating", "good", "ok", "")
    );
    assert_eq!(
        row(&state, "crossings").summary,
        "collisions 0  crossings 0  findings 0  sticks 3  total_length_mm 69"
    );
    let shown = state.summary();
    assert_eq!((shown.board_rev, shown.runs), (Some(1), 20));
    assert_eq!(shown.progress_text(), "board state 1, 20 of 20 runs");
}

/// C5 (R3): E1420 comes with the next `board_rev`; table and runs stay. The
/// next good state removes the error.
#[test]
fn unreadable_board_keeps_the_last_state() {
    let before = state_before(r#""board_rev":2"#);
    let state = state_before(r#""board_rev":3"#);
    let shown = state.summary();
    assert_eq!(shown.problems.len(), 1);
    assert_eq!(
        shown.problems[0].status_line(),
        "error E1420: cannot read board after save (error E0701: 'layout.kicad_pcb' is not a \
         KiCad 10 board (line 13: string not closed))"
    );
    assert_eq!(shown.board_rev, Some(2));
    assert_eq!(shown.layout, before.summary().layout);
    assert_eq!(shown.stats, before.summary().stats);
    assert_eq!(shown.runs, 20);

    let end = state_before("no such line");
    let shown = end.summary();
    assert_eq!((shown.board_rev, shown.runs), (Some(3), 20));
    assert_eq!(shown.problems, []);
    assert_eq!(row(&end, "decoupling").changed[0].after, "1.5");
}

/// C6 (R3): an `error` line of an older state is ignored.
#[test]
fn older_error_ignored() {
    let mut state = state_before("no such line");
    let before = state.summary().clone();
    state.apply(r#"{"kind":"error","board_rev":2,"code":"E1420","text":"old"}"#);
    assert_eq!(state.summary(), &before);
    assert_eq!(state.ignored, 3 + 1, "3 `params` lines and the old one");
}

/// R3: one check fails, the others go on: its error stays next to the new
/// lines of the same state, and the runs of the state before are gone.
#[test]
fn failed_check_stays_next_to_the_others() {
    let mut state = state_before(r#""board_rev":2"#);
    let error = r#"{"kind":"error","board_rev":2,"code":"E0703","text":"unknown ref 'C1'","check":"decoupling"}"#;
    state.apply(error);
    state.apply(error);
    state.apply(
        r#"{"kind":"layout","board_rev":2,"check":"crossings","summary":{"crossings":2},"changed":[],"findings":[]}"#,
    );
    let shown = state.summary();
    assert_eq!(shown.problems.len(), 1);
    assert_eq!(
        shown.problems[0].status_line(),
        "error E0703: decoupling: unknown ref 'C1'"
    );
    assert_eq!(row(&state, "crossings").summary, "crossings 2");
    assert_eq!(row(&state, "decoupling").board_rev, Some(1));
    assert_eq!((shown.stats.as_ref(), shown.runs), (None, 0));
    assert_eq!(shown.progress_text(), "board state 2");
}

/// C4 (R2): a check Studio does not know is a row like the others; lines
/// without the needed keys are skipped.
#[test]
fn unknown_check_and_broken_lines() {
    let mut state = LiveState::default();
    state.apply(r#"{"kind":"hello","live_version":1,"board_rev":0}"#);
    state.apply(
        r#"{"kind":"layout","board_rev":0,"check":"magic","summary":{"a":{"b":1},"c":null},
            "changed":[{"name":"X","key":"k","before":null,"after":true},{"name":1},7,
                       {"name":"Y","key":"k","before":1.23456,"after":1.23457,"trend":"worse"}]}"#
            .replace('\n', " ")
            .as_str(),
    );
    let magic = row(&state, "magic");
    assert_eq!(magic.summary, r#"a {"b":1}  c -"#);
    assert_eq!(
        magic.changed,
        [
            change("X", "k", "-", "true", ""),
            change("Y", "k", "1.23456", "1.23457", "worse"),
        ]
    );
    let before = state.summary().clone();
    for line in [
        r#"{"kind":"layout","board_rev":0}"#,
        r#"{"kind":"layout","board_rev":0,"check":5,"summary":{},"changed":[]}"#,
        r#"{"kind":"layout","board_rev":0,"check":"magic","summary":{}}"#,
        r#"{"kind":"layout","board_rev":0,"check":"magic","summary":[],"changed":[]}"#,
        r#"{"kind":"sound","board_rev":0,"check":"magic"}"#,
        r#"{"kind":"error","board_rev":0,"text":"no code"}"#,
    ] {
        state.apply(line);
    }
    assert_eq!(state.summary(), &before);
    assert_eq!(state.ignored, 6);
}

/// C3 (R2): changed values are highlighted for 2 s from their appearance,
/// also after the end of the stream; the same line again starts anew.
#[test]
fn highlight_ends_after_2_s() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut session = LiveSession::new(Box::new(CliLiveEngine::with_lookup(None, None, None)));
    session.attach(port);
    let (mut stream, _) = listener.accept().unwrap();
    let lines = recorded();
    for line in lines.iter().take_while(|l| !l.contains(r#""board_rev":2"#)) {
        writeln!(stream, "{line}").unwrap();
    }
    drop(stream);
    let start = Instant::now();
    while session.is_running() {
        assert!(start.elapsed() < Duration::from_secs(10), "no end");
        session.poll(Instant::now());
        sleep(Duration::from_millis(5));
    }
    assert_eq!(session.status(), &LiveStatus::Finished);
    // TC-012-1: the lines can arrive in more than one update, so the values
    // appeared in one of the updates, not always in the last one. It is the
    // last update with the full time.
    let left = |at: &Instant| session.highlight_left("decoupling", *at);
    let shown = session
        .update_times()
        .into_iter()
        .rfind(|at| left(at) == Some(HIGHLIGHT_TIME))
        .expect("an update with the full highlight time");
    let ms = Duration::from_millis;
    let late = shown + HIGHLIGHT_TIME - ms(1);
    assert_eq!(session.highlight_left("decoupling", late), Some(ms(1)));
    assert_eq!(session.repaint_after(late), Some(ms(1)));
    let off = shown + HIGHLIGHT_TIME;
    assert_eq!(session.highlight_left("decoupling", off), None);
    // Another check can appear later than this one.
    let all_off = *session.update_times().last().unwrap() + HIGHLIGHT_TIME;
    assert_eq!(session.repaint_after(all_off), None);
    assert_eq!(session.highlight_left("kelvin", shown), None);
}

/// Ends the program also when the test fails.
struct Live(Child);

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// C1 (R1) with the real `lohuwika live`: attach, move a part, spoil the
/// file.
#[test]
#[ignore = "needs LOHUWIKA_BIN (LoHuWiKa with live, LoHuWiKa#113)"]
fn needs_engine_live_board() {
    let engine = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let dir = tempfile::tempdir().unwrap();
    for name in ["layout.kicad_pcb", "lohuwika-layout.toml", "layout.cir"] {
        fs::copy(data(name), dir.path().join(name)).unwrap();
    }
    let board = dir.path().join("layout.kicad_pcb");
    let mut program = Live(
        Command::new(engine)
            .arg("live")
            .arg(&board)
            .args(["--live", "tcp:127.0.0.1:0", "--mc", "20", "--seed", "1"])
            .args(["--checks", "decoupling", "--netlist"])
            .arg(dir.path().join("layout.cir"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut errors = BufReader::new(program.0.stderr.take().unwrap());
    let mut notice = String::new();
    errors.read_line(&mut notice).unwrap();
    let port = notice.trim().strip_prefix("notice: live port ").unwrap();
    let mut session = LiveSession::new(Box::new(CliLiveEngine::with_lookup(None, None, None)));
    session.attach(port.parse().unwrap());
    let mut wait = |what: &str, done: &dyn Fn(&LiveSession) -> bool| {
        let start = Instant::now();
        while !done(&session) {
            assert!(start.elapsed() < Duration::from_secs(30), "{what}");
            assert_eq!(session.status(), &LiveStatus::Running, "{what}");
            session.poll(Instant::now());
            sleep(Duration::from_millis(5));
        }
        session.shown().clone()
    };
    let save = |text: &str| {
        let new = dir.path().join("new");
        fs::write(&new, text).unwrap();
        fs::rename(&new, &board).unwrap();
    };
    let state =
        |rev: u64| move |s: &LiveSession| s.shown().board_rev == Some(rev) && s.state().complete();
    let text = fs::read_to_string(&board).unwrap();
    wait("first state", &state(0));
    // C1 and the ends of its tracks: 3 mm to the right.
    let moved = text.replace("(at 19.5 15)", "(at 22.5 15)");
    let moved = moved.replace("(end 19.5 ", "(end 22.5 ");
    save(&moved);
    let shown = wait("moved part", &state(1));
    assert_eq!(
        shown.layout[0].changed[0],
        change("C1:U1", "distance_mm", "1.5", "4.5", "worse")
    );
    save(&text[..700]);
    let shown = wait("half a file", &|s| !s.shown().problems.is_empty());
    assert_eq!(shown.problems[0].code, "E1420");
    assert_eq!(shown.stats.as_ref().unwrap().done, 20);
    save(&text);
    let shown = wait("good again", &state(3));
    assert_eq!(shown.problems, []);
    assert_eq!(shown.layout[0].changed[0].after, "1.5");
}
