// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the netlist editor (studio#015).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::accesskit::Role;
use eframe::egui::{Color32, FontId, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{
    App, CHECK_BUTTON, FIND_LABEL, FIND_NEXT_BUTTON, KEEP_BUTTON, MESSAGES_HEADING, NAME_LABEL,
    NETLIST_LABEL, NEW_CASE_BUTTON, RELOAD_BUTTON, SAVE_CASE_BUTTON, Token, layout_job,
    token_color, tokens,
};
use studio_core::{
    CASE_TEMPLATE, CaseChecker, CheckOutcome, Error, FolderDialog, RunEvent, RunHandle, RunRequest,
    Runner,
};

struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

/// What the fake runner was asked to do; the test sets the end and stderr.
#[derive(Default)]
struct Calls {
    starts: Vec<PathBuf>,
    /// Case text on disk at each start.
    texts: Vec<String>,
    end: Option<RunEvent>,
    active: bool,
    stderr: String,
}

struct FakeRunner {
    calls: Arc<Mutex<Calls>>,
    last: RunEvent,
}

impl Runner for FakeRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let mut calls = self.calls.lock().unwrap();
        calls.starts.push(request.case.clone());
        calls
            .texts
            .push(fs::read_to_string(&request.case).unwrap_or_default());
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

    fn stderr(&self) -> String {
        self.calls.lock().unwrap().stderr.clone()
    }
}

/// Check command offered or not; the check prints `stderr`. The answer
/// to "offered?" comes after `PROBE_DELAY`, as from a slow engine start.
struct FakeChecker {
    offered: bool,
    stderr: String,
}

/// Longer than the few frames of one `harness.run()`: the answer of the
/// engine always arrives late, as on a slow CI runner.
const PROBE_DELAY: Duration = Duration::from_millis(300);

impl CaseChecker for FakeChecker {
    fn offered(&self) -> bool {
        std::thread::sleep(PROBE_DELAY);
        self.offered
    }

    fn check(&self, _case: &Path) -> Result<CheckOutcome, Error> {
        Ok(CheckOutcome {
            success: self.stderr.is_empty(),
            stderr: self.stderr.clone(),
        })
    }
}

/// Netlist with 10 lines; line 7 is the `.meas` line.
const CASE: &str = "* rc low pass
V1 in 0 1
R1 in out 1k
C1 out 0 1u
.tran 1u 5m
; note
.meas tran x max v(out)
.end
* end
* last
";

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    calls: Arc<Mutex<Calls>>,
    case: PathBuf,
}

fn setup_with(checker: FakeChecker) -> Setup {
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
    .with_case_checker(Arc::new(checker));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Ed");
    harness.run();
    click(&mut harness, "Create");
    let case = parent.path().join("Ed").join("cases").join("rc.cir");
    fs::write(&case, CASE).unwrap();
    harness.run();
    Setup {
        _parent: parent,
        harness,
        calls,
        case,
    }
}

fn setup() -> Setup {
    setup_with(FakeChecker {
        offered: false,
        stderr: String::new(),
    })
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

fn open_case(s: &mut Setup) {
    s.harness.get_by_label("rc.cir").click();
    s.harness.run();
}

fn type_text(harness: &mut Harness<'_, App>, text: &str) {
    let field = harness.get_by_role_and_label(Role::MultilineTextInput, NETLIST_LABEL);
    field.focus();
    field.type_text(text);
    harness.run();
}

fn editor_text(harness: &Harness<'_, App>) -> String {
    harness.state().editor().doc().unwrap().text().to_string()
}

fn end_run(s: &mut Setup, stderr: &str) {
    click(&mut s.harness, "Run");
    {
        let mut calls = s.calls.lock().unwrap();
        calls.stderr = stderr.to_string();
        calls.end = Some(RunEvent::Failed {
            error: Error::RunFailed {
                line: stderr.lines().next().unwrap_or("").to_string(),
            },
        });
    }
    s.harness.run();
}

#[test]
fn editor_shows_line_numbers_and_colours() {
    let mut s = setup();
    open_case(&mut s);
    s.harness.get_by_label("Editor: rc.cir");
    s.harness
        .get_by_role_and_label(Role::MultilineTextInput, NETLIST_LABEL);
    // 10 lines and the empty row after the last line end, width 2.
    for row in 1..=11 {
        s.harness.get_by_label(&format!("{row:>2}"));
    }
    assert!(s.harness.query_by_label("12").is_none());
    assert_eq!(editor_text(&s.harness), CASE);
    assert_eq!(
        s.harness.state().editor().window_title(),
        "LoHuWiKa Studio - rc.cir"
    );
}

#[test]
fn colours_of_comment_directive_element_value() {
    let text = "* comment\nR1 in out 1k ; tail\n.tran 1u 5m\n";
    let kinds: Vec<(&str, Token)> = tokens(text)
        .into_iter()
        .filter(|(_, token)| *token != Token::Plain)
        .map(|(range, token)| (&text[range], token))
        .collect();
    assert_eq!(
        kinds,
        [
            ("* comment", Token::Comment),
            ("R", Token::Element),
            ("1k", Token::Value),
            ("; tail", Token::Comment),
            (".tran", Token::Directive),
            ("1u", Token::Value),
            ("5m", Token::Value),
        ]
    );
    // Every byte has a colour class, no range twice.
    let mut end = 0;
    for (range, _) in tokens(text) {
        assert_eq!(range.start, end);
        end = range.end;
    }
    assert_eq!(end, text.len());

    let plain = Color32::WHITE;
    let mark = Color32::RED;
    let mut marks = BTreeMap::new();
    marks.insert(2, "bad".to_string());
    let job = layout_job(text, &marks, &FontId::monospace(12.0), plain, mark);
    let first = &job.sections[0];
    assert_eq!(
        &job.text[first.byte_range.start.0..first.byte_range.end.0],
        "* comment"
    );
    assert_eq!(first.format.color, token_color(Token::Comment, plain));
    assert_ne!(first.format.color, plain, "comment not plain");
    assert_eq!(first.format.background, Color32::TRANSPARENT);
    for section in &job.sections {
        let line = job.text[..section.byte_range.start.0].matches('\n').count() + 1;
        let marked = section.format.background == mark;
        assert_eq!(marked, line == 2, "only line 2 marked");
    }
}

#[test]
fn colours_not_from_values_in_first_word() {
    // A word starting with a digit at the line start is no value; a name
    // with digits is no value.
    let text = "1k R1\n";
    let kinds: Vec<Token> = tokens(text).into_iter().map(|(_, t)| t).collect();
    assert!(!kinds.contains(&Token::Value), "{kinds:?}");
    assert!(!kinds.contains(&Token::Element), "{kinds:?}");
}

#[test]
fn type_undo_redo() {
    let mut s = setup();
    open_case(&mut s);
    let undo_off = s
        .harness
        .get_by_role_and_label(Role::Button, "Undo")
        .accesskit_node()
        .is_disabled();
    assert!(undo_off, "nothing to undo yet");
    type_text(&mut s.harness, "XY");
    let typed = editor_text(&s.harness);
    assert_ne!(typed, CASE);
    assert!(typed.contains("XY"));
    click(&mut s.harness, "Undo");
    assert_eq!(editor_text(&s.harness), CASE);
    click(&mut s.harness, "Redo");
    assert_eq!(editor_text(&s.harness), typed);
    // Keyboard: Ctrl+Z, then Ctrl+Y.
    s.harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    s.harness.run();
    assert_eq!(editor_text(&s.harness), CASE);
    s.harness.key_press_modifiers(Modifiers::COMMAND, Key::Y);
    s.harness.run();
    assert_eq!(editor_text(&s.harness), typed);
}

#[test]
fn edit_without_save_shows_star_and_keeps_file() {
    let mut s = setup();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    s.harness.get_by_label("Editor: rc.cir *");
    assert_eq!(
        s.harness.state().editor().window_title(),
        "LoHuWiKa Studio - rc.cir *"
    );
    assert_eq!(fs::read_to_string(&s.case).unwrap(), CASE, "not saved");
}

#[test]
fn save_button_writes_file() {
    let mut s = setup();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    click(&mut s.harness, SAVE_CASE_BUTTON);
    s.harness.get_by_label("Editor: rc.cir");
    assert_eq!(
        fs::read_to_string(&s.case).unwrap(),
        editor_text(&s.harness)
    );
}

#[test]
fn run_saves_first() {
    let mut s = setup();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    let typed = editor_text(&s.harness);
    click(&mut s.harness, "Run");
    let calls = s.calls.lock().unwrap();
    assert_eq!(calls.starts, [s.case.clone()]);
    assert_eq!(
        calls.texts,
        std::slice::from_ref(&typed),
        "saved before the start"
    );
    drop(calls);
    s.harness.get_by_label("Editor: rc.cir");
    assert!(s.harness.query_by_label("Editor: rc.cir *").is_none());
    assert_eq!(fs::read_to_string(&s.case).unwrap(), typed);
}

#[test]
fn switching_case_saves_the_old_one() {
    let mut s = setup();
    let other = s.case.with_file_name("buck.cir");
    fs::write(&other, "* buck\n").unwrap();
    s.harness.run();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    let typed = editor_text(&s.harness);
    s.harness.get_by_label("buck.cir").click();
    s.harness.run();
    s.harness.get_by_label("Editor: buck.cir");
    assert_eq!(fs::read_to_string(&s.case).unwrap(), typed);
}

#[test]
fn run_error_marks_line_and_jumps() {
    let mut s = setup();
    open_case(&mut s);
    let message = "error E1002: .meas x: bad (line 7)";
    end_run(&mut s, &format!("{message}\nsecond line\n"));
    s.harness.get_by_label(MESSAGES_HEADING);
    let messages = s.harness.state().editor().messages();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].line, Some(7));
    // Line 7 marked: its number has the message as tooltip.
    s.harness.get_by_label(" 7").hover();
    s.harness.run();
    assert_eq!(
        s.harness.get_all_by_label(message).count(),
        2,
        "list entry and tooltip"
    );
    assert!(s.harness.query_by_label("Line 7").is_none());
    s.harness.get_by_role_and_label(Role::Link, message).click();
    s.harness.run();
    s.harness.get_by_label("Line 7");
    // Message without line: listed, no link.
    s.harness.get_by_label("second line");
    assert!(
        s.harness
            .query_by_role_and_label(Role::Link, "second line")
            .is_none()
    );
}

#[test]
fn error_beyond_end_listed_without_jump() {
    let mut s = setup();
    open_case(&mut s);
    let message = "error E1002: .meas x: bad (line 999)";
    end_run(&mut s, message);
    s.harness.get_by_label(message);
    assert!(
        s.harness
            .query_by_role_and_label(Role::Link, message)
            .is_none()
    );
    s.harness.get_by_label(message).click();
    s.harness.run();
    assert!(s.harness.query_by_label("Line 999").is_none());
    assert_eq!(s.harness.state().editor().status(), "");
    assert_eq!(editor_text(&s.harness), CASE);
}

#[test]
fn messages_of_another_file_not_marked() {
    let mut s = setup();
    open_case(&mut s);
    end_run(&mut s, "/x/models.inc:7: error: bad model\n");
    let messages = s.harness.state().editor().messages();
    assert_eq!(messages[0].line, None);
    s.harness.get_by_label(" 7").hover();
    s.harness.run();
    assert_eq!(
        s.harness
            .get_all_by_label("/x/models.inc:7: error: bad model")
            .count(),
        1,
        "no tooltip at line 7"
    );
}

#[test]
fn find_next_and_not_found() {
    let mut s = setup();
    open_case(&mut s);
    let field = s.harness.get_by_role_and_label(Role::TextInput, FIND_LABEL);
    field.focus();
    field.type_text("OUT");
    s.harness.run();
    click(&mut s.harness, FIND_NEXT_BUTTON);
    s.harness.get_by_label("Line 3");
    click(&mut s.harness, FIND_NEXT_BUTTON);
    s.harness.get_by_label("Line 4");
    let field = s.harness.get_by_role_and_label(Role::TextInput, FIND_LABEL);
    field.focus();
    field.type_text("zzz");
    s.harness.run();
    click(&mut s.harness, FIND_NEXT_BUTTON);
    s.harness.get_by_label("not found");
    assert_eq!(editor_text(&s.harness), CASE);
}

#[test]
fn check_hidden_without_check_command() {
    let mut s = setup();
    open_case(&mut s);
    // Hidden after the answer, not only while asking.
    wait_until(&mut s.harness, "check probe", |app| {
        !app.editor().check_asking()
    });
    s.harness
        .get_by_role_and_label(Role::Button, SAVE_CASE_BUTTON);
    assert!(
        s.harness
            .query_by_role_and_label(Role::Button, CHECK_BUTTON)
            .is_none()
    );
}

#[test]
fn check_shown_and_marks_lines_when_offered() {
    let mut s = setup_with(FakeChecker {
        offered: true,
        stderr: "error E1000: x (line 3)\n".to_string(),
    });
    open_case(&mut s);
    assert!(
        s.harness
            .query_by_role_and_label(Role::Button, CHECK_BUTTON)
            .is_none(),
        "hidden while the engine has not answered"
    );
    wait_until(&mut s.harness, "check probe", |app| {
        !app.editor().check_asking()
    });
    type_text(&mut s.harness, "XY");
    let typed = editor_text(&s.harness);
    click(&mut s.harness, CHECK_BUTTON);
    // The check runs on a thread.
    wait_until(&mut s.harness, "check result", |app| {
        !app.editor().messages().is_empty()
    });
    s.harness.get_by_label("Check failed");
    assert_eq!(s.harness.state().editor().messages()[0].line, Some(3));
    assert_eq!(fs::read_to_string(&s.case).unwrap(), typed, "saved first");
    assert!(s.calls.lock().unwrap().starts.is_empty(), "no simulation");
}

#[test]
fn new_case_has_template() {
    let mut s = setup();
    click(&mut s.harness, NEW_CASE_BUTTON);
    let path = s.case.with_file_name("new-case.cir");
    assert_eq!(fs::read_to_string(&path).unwrap(), CASE_TEMPLATE);
    assert!(CASE_TEMPLATE.contains("\n.tran "));
    s.harness.get_by_label("Editor: new-case.cir");
    assert_eq!(editor_text(&s.harness), CASE_TEMPLATE);
    // Selected for Run.
    let run = s.harness.get_by_role_and_label(Role::Button, "Run");
    assert!(!run.accesskit_node().is_disabled());
}

#[test]
fn new_case_error_shows_exact_text() {
    let mut s = setup();
    let cases = s.case.parent().unwrap().to_path_buf();
    fs::remove_dir_all(&cases).unwrap();
    click(&mut s.harness, NEW_CASE_BUTTON);
    assert!(s.harness.state().editor().doc().is_none());
    let error = s.harness.state().editor().error().unwrap();
    assert_eq!(error.code(), "STU014");
    assert!(!cases.exists());
}

fn change_on_disk(path: &Path, text: &str) {
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(path, text).unwrap();
}

#[test]
fn changed_on_disk_reload() {
    let mut s = setup();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    change_on_disk(&s.case, "* changed by someone else\n");
    s.harness.run();
    s.harness.get_by_label(&format!(
        "error STU130: {} changed on disk. Reload or keep your version?",
        s.case.display()
    ));
    s.harness.get_by_role_and_label(Role::Button, KEEP_BUTTON);
    click(&mut s.harness, RELOAD_BUTTON);
    assert_eq!(editor_text(&s.harness), "* changed by someone else\n");
    assert!(s.harness.query_by_label_contains("STU130").is_none());
    s.harness.get_by_label("Editor: rc.cir");
}

#[test]
fn changed_on_disk_keep_my_version() {
    let mut s = setup();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    let typed = editor_text(&s.harness);
    change_on_disk(&s.case, "* changed by someone else\n");
    s.harness.run();
    s.harness.get_by_role_and_label(Role::Button, RELOAD_BUTTON);
    click(&mut s.harness, KEEP_BUTTON);
    assert_eq!(editor_text(&s.harness), typed);
    assert!(s.harness.query_by_label_contains("STU130").is_none());
    s.harness.get_by_label("Editor: rc.cir *");
    assert_eq!(
        fs::read_to_string(&s.case).unwrap(),
        "* changed by someone else\n"
    );
}

/// True when `file` can still be opened for writing, as for root despite
/// the read-only flag. Opens in append mode and writes nothing.
fn file_is_writable(file: &Path) -> bool {
    fs::OpenOptions::new().append(true).open(file).is_ok()
}

#[test]
fn save_error_keeps_text() {
    let mut s = setup();
    open_case(&mut s);
    type_text(&mut s.harness, "XY");
    let typed = editor_text(&s.harness);
    let mut permissions = fs::metadata(&s.case).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&s.case, permissions.clone()).unwrap();
    let root = file_is_writable(&s.case);
    if root {
        // As root a read-only file stays writable: a folder in its place
        // cannot be written by anyone.
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&s.case, permissions.clone()).unwrap();
        fs::remove_file(&s.case).unwrap();
        fs::create_dir(&s.case).unwrap();
    }
    click(&mut s.harness, SAVE_CASE_BUTTON);
    s.harness
        .get_by_label_contains(&format!("error STU131: cannot save {}: ", s.case.display()));
    assert_eq!(editor_text(&s.harness), typed);
    s.harness.get_by_label("Editor: rc.cir *");
    // Run does not start with an unsaved case.
    click(&mut s.harness, "Run");
    assert!(s.calls.lock().unwrap().starts.is_empty());
    if !root {
        assert_eq!(fs::read_to_string(&s.case).unwrap(), CASE);
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&s.case, permissions).unwrap();
    }
}
