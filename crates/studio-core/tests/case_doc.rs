// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Netlist editor logic (studio#015): case file, undo, save, disk changes,
//! LoHuWiKa line messages, check probe.

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use studio_core::{
    CASE_TEMPLATE, CaseCheck, CaseChecker, CaseDoc, CheckOutcome, CliCaseChecker, CliRunner, Error,
    LineMessage, RunEvent, RunRequest, Runner, UNDO_MAX, line_count, line_messages, line_number,
    line_of, line_range, new_case, offers_check,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");

fn case(dir: &Path, text: &str) -> PathBuf {
    let path = dir.join("rc.cir");
    fs::write(&path, text).unwrap();
    path
}

#[test]
fn undo_redo_returns_to_each_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = CaseDoc::open(&case(dir.path(), "* a\n")).unwrap();
    assert!(!doc.can_undo());
    doc.edit("* a\nR1 1 0 1k\n".to_string());
    doc.edit("* a\nR1 1 0 2k\n".to_string());
    assert!(doc.undo());
    assert_eq!(doc.text(), "* a\nR1 1 0 1k\n");
    assert!(doc.undo());
    assert_eq!(doc.text(), "* a\n");
    assert!(!doc.undo(), "nothing left to undo");
    assert_eq!(doc.text(), "* a\n");
    assert!(doc.redo());
    assert_eq!(doc.text(), "* a\nR1 1 0 1k\n");
    assert!(doc.redo());
    assert_eq!(doc.text(), "* a\nR1 1 0 2k\n");
    assert!(!doc.redo(), "nothing left to redo");
    // A new edit drops the redo steps.
    doc.undo();
    doc.edit("x".to_string());
    assert!(!doc.can_redo());
}

#[test]
fn same_text_is_no_undo_step() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = CaseDoc::open(&case(dir.path(), "* a\n")).unwrap();
    doc.edit("* a\n".to_string());
    assert!(!doc.can_undo());
    assert!(!doc.is_modified());
}

#[test]
fn save_writes_file_and_clears_modified() {
    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "* a\n");
    let mut doc = CaseDoc::open(&path).unwrap();
    doc.edit("* b\n".to_string());
    assert!(doc.is_modified());
    assert_eq!(fs::read_to_string(&path).unwrap(), "* a\n", "no save yet");
    doc.save().unwrap();
    assert!(!doc.is_modified());
    assert_eq!(fs::read_to_string(&path).unwrap(), "* b\n");
    assert!(!doc.check_disk(), "own save is no change on disk");
}

#[test]
fn save_error_keeps_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "* a\n");
    let mut doc = CaseDoc::open(&path).unwrap();
    doc.edit("* b\n".to_string());
    // A folder in place of the file: cannot be written, also for root.
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let error = doc.save().unwrap_err();
    assert_eq!(error.code(), "STU131");
    assert!(
        error
            .to_string()
            .starts_with(&format!("cannot save {}: ", path.display())),
        "{error}"
    );
    assert_eq!(doc.text(), "* b\n");
    assert!(doc.is_modified());
}

#[test]
fn open_missing_file_is_stu132() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gone.cir");
    let error = CaseDoc::open(&path).unwrap_err();
    assert_eq!(error.code(), "STU132");
    assert!(
        error
            .to_string()
            .starts_with(&format!("cannot read {}: ", path.display()))
    );
}

/// Writes `text` so that the modification time or size surely differs.
fn change_on_disk(path: &Path, text: &str) {
    std::thread::sleep(Duration::from_millis(20));
    fs::write(path, text).unwrap();
}

#[test]
fn change_on_disk_asks_reload() {
    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "* a\n");
    let mut doc = CaseDoc::open(&path).unwrap();
    doc.edit("* mine\n".to_string());
    assert!(!doc.check_disk());
    assert_eq!(doc.conflict(), None);
    change_on_disk(&path, "* theirs, longer\n");
    assert!(doc.check_disk());
    let conflict = doc.conflict().unwrap();
    assert_eq!(conflict.code(), "STU130");
    assert_eq!(
        conflict.to_string(),
        format!(
            "{} changed on disk. Reload or keep your version?",
            path.display()
        )
    );
    assert_eq!(doc.text(), "* mine\n", "nothing taken before the choice");
    doc.reload().unwrap();
    assert_eq!(doc.text(), "* theirs, longer\n");
    assert!(!doc.is_modified());
    assert_eq!(doc.conflict(), None);
    // Reload is one undo step.
    doc.undo();
    assert_eq!(doc.text(), "* mine\n");
}

#[test]
fn change_on_disk_keep_mine() {
    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "* a\n");
    let mut doc = CaseDoc::open(&path).unwrap();
    change_on_disk(&path, "* theirs, longer\n");
    assert!(doc.check_disk());
    doc.keep_mine();
    assert_eq!(doc.conflict(), None);
    assert!(!doc.check_disk(), "asked once per change");
    assert_eq!(doc.text(), "* a\n");
    assert!(doc.is_modified(), "differs from the file now");
    assert_eq!(fs::read_to_string(&path).unwrap(), "* theirs, longer\n");
}

#[test]
fn same_content_on_disk_is_no_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "* a\n");
    let mut doc = CaseDoc::open(&path).unwrap();
    change_on_disk(&path, "* a\n");
    assert!(!doc.check_disk());
    fs::remove_file(&path).unwrap();
    assert!(!doc.check_disk(), "missing file: save writes it again");
}

#[test]
fn find_wraps_and_ignores_case() {
    let dir = tempfile::tempdir().unwrap();
    let doc = CaseDoc::open(&case(dir.path(), "* rc\nR1 in out 1k\n.TRAN 1u 1m\n")).unwrap();
    assert_eq!(doc.find(".tran", 0), Some(18..23));
    assert_eq!(doc.find("r", 0), Some(2..3));
    assert_eq!(doc.find("r", 3), Some(5..6));
    assert_eq!(doc.find("r", 6), Some(20..21));
    assert_eq!(doc.find("r", 21), Some(2..3), "from the start again");
    assert_eq!(doc.find("nope", 0), None);
    assert_eq!(doc.find("", 0), None);
}

#[test]
fn lines_of_text() {
    assert_eq!(line_count(""), 1);
    assert_eq!(line_count("a\nb\n"), 2);
    assert_eq!(line_range("a\nbc\r\nd", 2), Some(2..4));
    assert_eq!(line_range("a\nbc\nd", 3), Some(5..6));
    assert_eq!(line_range("a\nb\n", 3), None);
    assert_eq!(line_range("a", 0), None);
    assert_eq!(line_range("a", 999), None);
}

#[test]
fn new_case_has_tran_and_one_comment() {
    let dir = tempfile::tempdir().unwrap();
    let first = new_case(dir.path()).unwrap();
    assert_eq!(first, dir.path().join("new-case.cir"));
    let text = fs::read_to_string(&first).unwrap();
    assert_eq!(text, CASE_TEMPLATE);
    assert!(text.lines().any(|l| l.starts_with(".tran ")));
    assert_eq!(text.lines().filter(|l| l.starts_with('*')).count(), 1);
    let second = new_case(dir.path()).unwrap();
    assert_eq!(second, dir.path().join("new-case-2.cir"));
    assert_eq!(fs::read_to_string(&first).unwrap(), CASE_TEMPLATE);
}

#[test]
fn new_case_error_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-folder");
    let error = new_case(&missing).unwrap_err();
    assert_eq!(error.code(), "STU014");
    assert!(!missing.exists());
}

#[test]
fn line_numbers_from_lohuwika_messages() {
    let case = Path::new("/p/cases/rc.cir");
    // Form of LoHuWiKa import diagnostics: `<netlist>:<n>: error ...`.
    assert_eq!(
        line_number(
            "/p/cases/rc.cir:6: error: .meas: directive not supported",
            case
        ),
        Some(6)
    );
    assert_eq!(line_number("rc.cir:3: warning: x", case), Some(3));
    // `(line <n>)` in the message text (E1002 of `.meas`).
    assert_eq!(
        line_number("error E1002: .meas x: bad (line 7)", case),
        Some(7)
    );
    assert_eq!(
        line_number(
            "/p/cases/rc.cir:9: error E1002: .meas f: empty window (line 6)",
            case
        ),
        Some(9),
        "location wins"
    );
}

#[test]
fn line_numbers_not_guessed() {
    let case = Path::new("/p/cases/rc.cir");
    assert_eq!(line_number("lohuwika: error: cannot read 'x'", case), None);
    assert_eq!(
        line_number("error E1002: .meas a: empty window", case),
        None
    );
    assert_eq!(
        line_number("deadline 7 missed", case),
        None,
        "not a word start"
    );
    assert_eq!(line_number("line 0 is no line", case), None);
    assert_eq!(
        line_number("/p/lib/models.inc:4: error: bad (line 4)", case),
        None,
        "another file"
    );
}

/// Windows paths as plain text (studio#036): the tests run on every OS.
#[test]
fn windows_line_of_case_with_drive_letter() {
    let case = Path::new(r"C:\p\cases\rc.cir");
    assert_eq!(
        line_number(r"C:\p\cases\rc.cir:4: error: bad", case),
        Some(4)
    );
    assert_eq!(line_number("rc.cir:3: warning: x", case), Some(3));
    assert_eq!(
        line_number(
            "C:/p/cases/rc.cir:5: error: bad",
            Path::new("C:/p/cases/rc.cir")
        ),
        Some(5)
    );
    assert_eq!(
        line_number("error E1002: .meas x: bad (line 7)", case),
        Some(7),
        "no location"
    );
    assert_eq!(
        line_number(r"C:\p\x.inc: error: bad (line 4)", case),
        Some(4),
        "drive without a line number is no location"
    );
    assert_eq!(
        line_number("C: error: bad (line 4)", case),
        Some(4),
        "`C:` alone"
    );
}

#[test]
fn windows_line_of_included_file_not_marked() {
    let case = Path::new(r"C:\p\cases\rc.cir");
    assert_eq!(
        line_number(r"C:\p\lib\models.inc:4: error: bad (line 4)", case),
        None,
        "another file"
    );
    assert_eq!(
        line_number("C:/p/lib/models.inc:4: error: bad (line 4)", case),
        None,
        "another file, forward slashes"
    );
    assert_eq!(
        line_number(r"D:\p\cases\rc.cir:4: error: bad (line 4)", case),
        None,
        "same name on another drive"
    );
    assert_eq!(
        line_number(r"C:\p\cases\rc.cir:x: error: bad", case),
        None,
        "no number after the case"
    );
}

#[test]
fn line_messages_of_failed_and_finished_run() {
    let case = Path::new("/p/rc.cir");
    let stderr = "error E1002: .meas x: bad (line 7)\nsecond line\n\n";
    assert_eq!(
        line_messages(stderr, case, true),
        [
            LineMessage {
                text: "error E1002: .meas x: bad (line 7)".to_string(),
                line: Some(7)
            },
            LineMessage {
                text: "second line".to_string(),
                line: None
            },
        ]
    );
    assert_eq!(
        line_messages(stderr, case, false),
        [LineMessage {
            text: "error E1002: .meas x: bad (line 7)".to_string(),
            line: Some(7)
        }]
    );
    assert!(line_messages("name | value\n", case, false).is_empty());
}

fn wait_end(runner: &mut CliRunner) -> RunEvent {
    let start = Instant::now();
    loop {
        let event = runner.poll();
        if event != RunEvent::Running {
            return event;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "run hangs");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn runner_keeps_whole_stderr_of_failed_run() {
    let dir = tempfile::tempdir().unwrap();
    let mut text = "fail 1 error E1002: .meas x: bad (line 7)\n".to_string();
    for n in 2..=10 {
        text.push_str(&format!("* line {n}\n"));
    }
    let path = case(dir.path(), &text);
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(FAKE)), None, None);
    assert_eq!(runner.stderr(), "");
    runner
        .start(RunRequest {
            case: path.clone(),
            results_dir: dir.path().to_path_buf(),
        })
        .unwrap();
    let RunEvent::Failed { error } = wait_end(&mut runner) else {
        panic!("run did not fail");
    };
    assert_eq!(
        error.to_string(),
        "simulation failed: error E1002: .meas x: bad (line 7)"
    );
    let messages = line_messages(&runner.stderr(), &path, true);
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].line, Some(7));
    assert_eq!(messages[1].text, "second line");
}

#[test]
fn runner_stderr_cleared_by_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "fail 1 boom\n");
    let mut runner = CliRunner::with_lookup(Some(PathBuf::from(FAKE)), None, None);
    let request = RunRequest {
        case: path.clone(),
        results_dir: dir.path().to_path_buf(),
    };
    runner.start(request.clone()).unwrap();
    wait_end(&mut runner);
    assert!(runner.stderr().starts_with("boom"));
    fs::write(&path, "ok\n").unwrap();
    runner.start(request).unwrap();
    assert_eq!(runner.stderr(), "", "no old messages while running");
    assert!(matches!(wait_end(&mut runner), RunEvent::Finished { .. }));
    assert_eq!(runner.stderr(), "");
}

#[test]
fn check_offered_only_with_usage_line() {
    assert!(offers_check(
        "Usage:\n  lohuwika run [options] <netlist>\n  lohuwika check <netlist>   check\n"
    ));
    // LoHuWiKa `dev` 2026-12-14: no check command.
    assert!(!offers_check(
        "Usage:\n  lohuwika run [options] <netlist>   simulate\n  ... .check <name> [min=<v>]\n"
    ));
    assert!(!offers_check(""));
}

#[test]
fn cli_check_probe_and_run_with_fake_engine() {
    // Without FAKE_ENGINE_CHECK the fake lists no check (like LoHuWiKa dev).
    let checker = CliCaseChecker::with_engine(PathBuf::from(FAKE));
    assert!(!checker.offered());
    let missing = CliCaseChecker::with_engine(PathBuf::from("/no/such/lohuwika"));
    assert!(!missing.offered());
    let error = missing.check(Path::new("x.cir")).unwrap_err();
    assert_eq!(error.code(), "STU033");

    let dir = tempfile::tempdir().unwrap();
    let path = case(dir.path(), "fail 1 error E1000: x (line 3)\n");
    let outcome = checker.check(&path).unwrap();
    assert_eq!(
        outcome,
        CheckOutcome {
            success: false,
            stderr: "error E1000: x (line 3)\n".to_string()
        }
    );
    fs::write(&path, "* fine\n").unwrap();
    assert!(checker.check(&path).unwrap().success);
}

struct FixedChecker(bool);

impl CaseChecker for FixedChecker {
    fn offered(&self) -> bool {
        self.0
    }
    fn check(&self, _case: &Path) -> Result<CheckOutcome, Error> {
        Ok(CheckOutcome {
            success: true,
            stderr: String::new(),
        })
    }
}

fn wait_known(check: &mut CaseCheck) -> bool {
    let start = Instant::now();
    loop {
        let offered = check.offered();
        if !check.asking() {
            return offered;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "probe hangs");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn case_check_does_not_block() {
    let mut yes = CaseCheck::new(Arc::new(FixedChecker(true)));
    assert!(yes.asking());
    assert!(wait_known(&mut yes));
    let mut no = CaseCheck::new(Arc::new(FixedChecker(false)));
    assert!(!wait_known(&mut no));

    assert!(yes.start(Path::new("a.cir")));
    assert!(!yes.start(Path::new("b.cir")), "one check at a time");
    let start = Instant::now();
    let (case, result) = loop {
        if let Some(done) = yes.poll() {
            break done;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "check hangs");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(case, Path::new("a.cir"));
    assert!(result.unwrap().success);
    assert!(!yes.is_running());
}

// ---- studio#039: undo limit and `line_of` --------------------------------

/// Undo steps until there is none; the texts after each step.
fn undo_all(doc: &mut CaseDoc) -> Vec<String> {
    let mut texts = Vec::new();
    while doc.undo() {
        texts.push(doc.text().to_string());
    }
    texts
}

/// R5 positive: `UNDO_MAX` edits are all kept; undo returns to the file.
#[test]
fn undo_keeps_undo_max_steps() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = CaseDoc::open(&case(dir.path(), "orig\n")).unwrap();
    for i in 0..UNDO_MAX {
        doc.edit(format!("edit {i}\n"));
    }
    let texts = undo_all(&mut doc);
    assert_eq!(texts.len(), UNDO_MAX);
    assert_eq!(doc.text(), "orig\n");
    assert!(!doc.can_undo());
}

/// C6 (R5) negative: `UNDO_MAX + 1` edits: `UNDO_MAX` steps, the oldest
/// (the file text) is dropped; redo still reaches the last edit.
#[test]
fn undo_drops_oldest_after_undo_max() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = CaseDoc::open(&case(dir.path(), "orig\n")).unwrap();
    for i in 0..=UNDO_MAX {
        doc.edit(format!("edit {i}\n"));
    }
    let texts = undo_all(&mut doc);
    assert_eq!(texts.len(), UNDO_MAX);
    assert_eq!(doc.text(), "edit 0\n");
    assert!(!texts.iter().any(|t| t == "orig\n"));
    assert!(!doc.undo());
    assert_eq!(doc.text(), "edit 0\n");
    while doc.redo() {}
    assert_eq!(doc.text(), format!("edit {UNDO_MAX}\n"));
}

/// C7 (R6): first line, just after a line end, past the end.
#[test]
fn line_of_offsets() {
    let text = "a\nbc\r\nd\n";
    assert_eq!(line_of(text, 0), 1);
    assert_eq!(line_of(text, 2), 2, "just after the first line end");
    assert_eq!(line_of(text, 6), 3, "after \\r\\n");
    assert_eq!(line_of(text, text.len()), 4);
    assert_eq!(line_of(text, 999), 4, "past the end: line ends + 1");
    assert_eq!(line_of("", 5), 1);
}

/// R6 negative: the line end itself still belongs to its line.
#[test]
fn line_of_line_end_is_same_line() {
    let text = "a\nbc\nd";
    assert_eq!(line_of(text, 1), 1);
    assert_eq!(line_of(text, 4), 2);
    assert_ne!(line_of(text, 1), line_of(text, 2));
}
