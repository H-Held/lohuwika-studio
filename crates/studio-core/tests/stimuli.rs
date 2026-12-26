// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Device and stimulus editor (studio#020): project file model, round trip,
//! stimulus forms and previews, placement of `check-project` problems. The
//! checker is `fake-engine` or an in-process fake here; the `#[ignore]` tests
//! at the end use the real `lohuwika check-project` (LoHuWiKa#335).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use studio_core::{
    CHECK_COPY_PREFIX, CliProjectChecker, Error, Mode, NO_PREVIEW_VALUE, PreviewContext, Problem,
    ProjectChecker, ProjectDoc, RANDOM_NOTE, StimulusEditor, StimulusForm, Sweep, SweepKind,
    TolItem, TolTarget, Tolerance, check_project_args, parse_check_json, preview, tests_file,
};

const FAKE: &str = env!("CARGO_BIN_EXE_fake-engine");
const WAIT: Duration = Duration::from_secs(10);

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/stimuli")
        .join(name)
}

/// Copy of the fan-board example in a new folder; returns the folder and
/// the project file.
fn fan_board() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    for name in ["board.cir", "fan-board.net", "fan-board.lohuwika.toml"] {
        fs::copy(data(name), dir.path().join(name)).unwrap();
    }
    let file = dir.path().join("fan-board.lohuwika.toml");
    (dir, file)
}

fn project_with(text: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("p.lohuwika.toml");
    fs::write(&file, text).unwrap();
    (dir, file)
}

/// In-process checker: answers `problems` and records each checked text.
#[derive(Default)]
struct FakeChecker {
    problems: Mutex<Vec<Problem>>,
    texts: Mutex<Vec<String>>,
}

impl ProjectChecker for FakeChecker {
    fn check(&self, file: &Path, _libraries: &[PathBuf]) -> Result<Vec<Problem>, Error> {
        self.texts
            .lock()
            .unwrap()
            .push(fs::read_to_string(file).unwrap());
        Ok(self.problems.lock().unwrap().clone())
    }
}

fn problem(code: &str, key: &str, message: &str) -> Problem {
    Problem {
        code: code.to_string(),
        message: message.to_string(),
        line: 1,
        key: key.to_string(),
    }
}

// ----- R1: devices -----

// C1 (R1): all devices of the example sidecar are listed with their keys.
#[test]
fn example_lists_all_devices() {
    let doc = ProjectDoc::open(&data("fan-board.lohuwika.toml")).unwrap();
    let devices = doc.devices();
    let names: Vec<&str> = devices.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["battery", "fan", "strip"]);
    assert_eq!(devices[0].part, "generic_battery_li_lfp");
    assert_eq!(
        devices[0].nodes,
        [
            ("p".to_string(), "J1.1".to_string()),
            ("n".to_string(), "J1.2".to_string())
        ]
    );
    assert_eq!(
        devices[0].params,
        [
            ("cells_series".to_string(), "4".to_string()),
            ("soc_init".to_string(), "0.9".to_string())
        ]
    );
    assert_eq!(devices[1].nodes.len(), 4);
    assert_eq!(
        devices[2].stimulus,
        [("dim".to_string(), "steps 0:1 1.5:0.5".to_string())]
    );
    assert_eq!(doc.netlist().as_deref(), Some("board.cir"));
}

// R1 negative: `devices` in another form than [[devices]] gives no devices,
// and adding one is refused with STU206; the text stays.
#[test]
fn devices_in_other_form_are_not_changed() {
    let text = "format_version = \"1.0\"\ndevices = [ { name = \"x\" } ]\n";
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
    assert!(doc.devices().is_empty());
    let error = doc.add_device("y", "generic_resistor", &[]).unwrap_err();
    assert_eq!(error.code(), "STU206");
    assert_eq!(
        error.to_string(),
        "'devices' has a form the editor does not change; edit it in the file"
    );
    assert_eq!(doc.text(), text);
}

// R1: add, edit and remove change only their own lines.
#[test]
fn add_edit_remove_device() {
    let (_dir, file) = fan_board();
    let mut doc = ProjectDoc::open(&file).unwrap();
    let before = doc.text();
    doc.set_node(1, "pwm", "net:pwm");
    doc.set_param(2, "length", "5 m");
    doc.set_param(0, "cells_series", "8");
    doc.remove_param(0, "soc_init");
    doc.set_stimulus(0, "cell_temp", "constant 40");
    doc.add_device(
        "load",
        "generic_resistor",
        &["p".to_string(), "n".to_string()],
    )
    .unwrap();
    let expected = before
        .replace(
            "params = { cells_series = 4, soc_init = 0.9 }",
            "params = { cells_series = 8 }\nstimulus = { cell_temp = \"constant 40\" }",
        )
        .replace("pwm = \"J2.4\"", "pwm = \"net:pwm\"")
        .replace("length = \"2 m\"", "length = \"5 m\"")
        .replace(
            "stimulus = { dim = \"steps 0:1 1.5:0.5\" }\n",
            "stimulus = { dim = \"steps 0:1 1.5:0.5\" }\n\n[[devices]]\nname = \"load\"\npart = \"generic_resistor\"\nnodes = { p = \"\", n = \"\" }\n",
        );
    assert_eq!(doc.text(), expected);
    doc.remove_device(3);
    doc.remove_stimulus(0, "cell_temp");
    assert_eq!(
        doc.text(),
        before
            .replace(
                "params = { cells_series = 4, soc_init = 0.9 }",
                "params = { cells_series = 8 }"
            )
            .replace("pwm = \"J2.4\"", "pwm = \"net:pwm\"")
            .replace("length = \"2 m\"", "length = \"5 m\"")
    );
}

// C8 (R1): removing a device and cancelling the dialog keeps it; the file
// is unchanged and nothing is modified.
#[test]
fn cancelled_removal_keeps_device() {
    let (dir, file) = fan_board();
    let before = fs::read(&file).unwrap();
    let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
    editor.load(Some(dir.path()), Vec::new());
    editor.request_remove(1);
    assert_eq!(editor.pending_remove(), Some(1));
    editor.cancel_remove();
    assert_eq!(editor.pending_remove(), None);
    let doc = editor.doc().unwrap();
    assert_eq!(doc.devices().len(), 3);
    assert_eq!(doc.devices()[1].name, "fan");
    assert!(!doc.is_modified());
    assert_eq!(fs::read(&file).unwrap(), before);
    // Confirmed, it goes.
    editor.request_remove(1);
    editor.confirm_remove(Instant::now());
    let names: Vec<String> = editor
        .doc()
        .unwrap()
        .devices()
        .into_iter()
        .map(|d| d.name)
        .collect();
    assert_eq!(names, ["battery", "strip"]);
    assert_eq!(fs::read(&file).unwrap(), before);
}

// ----- R4: round trip -----

// C5 (R4): open, save, reload without change gives a byte-identical file.
#[test]
fn unchanged_save_is_byte_identical() {
    let (_dir, file) = fan_board();
    let before = fs::read(&file).unwrap();
    let mut doc = ProjectDoc::open(&file).unwrap();
    assert_eq!(doc.text().as_bytes(), before.as_slice());
    assert!(!doc.is_modified());
    doc.save().unwrap();
    assert_eq!(fs::read(&file).unwrap(), before);
    let again = ProjectDoc::open(&file).unwrap();
    assert_eq!(again.text().as_bytes(), before.as_slice());
}

// R4: an edit and its undo give the same bytes again; comments, order and
// [[tests]] stay.
#[test]
fn edit_and_undo_gives_same_bytes() {
    let (_dir, file) = fan_board();
    let before = fs::read_to_string(&file).unwrap();
    let mut doc = ProjectDoc::open(&file).unwrap();
    doc.set_stimulus(2, "dim", "ramp 0 1 0 1");
    assert!(doc.is_modified());
    doc.set_stimulus(2, "dim", "steps 0:1 1.5:0.5");
    assert_eq!(doc.text(), before);
    assert!(!doc.is_modified());
}

// C6 (R4): unknown keys (`foo = 1` at the top, `bar = 2` in a device) stay
// after another field is edited and saved; only the edited line changes.
#[test]
fn unknown_keys_stay_after_save() {
    let (_dir, file) = fan_board();
    let original = fs::read_to_string(&file)
        .unwrap()
        .replace(
            "netlist = \"board.cir\"",
            "netlist = \"board.cir\"\nfoo = 1",
        )
        .replace(
            "params = { length = \"2 m\" }",
            "params = { length = \"2 m\" }\nbar = 2 # kept",
        );
    fs::write(&file, &original).unwrap();
    let mut doc = ProjectDoc::open(&file).unwrap();
    doc.set_param(2, "length", "3 m");
    doc.save().unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    assert!(saved.contains("\nfoo = 1\n"), "{saved}");
    assert!(saved.contains("\nbar = 2 # kept\n"), "{saved}");
    assert_eq!(
        saved,
        original.replace("length = \"2 m\"", "length = \"3 m\"")
    );
    // The previous version is the backup.
    assert_eq!(
        fs::read_to_string(studio_core::backup_path(&file)).unwrap(),
        original
    );
}

// C7: a sidecar with a syntax error is STU200 with line and column; there is
// no document, so the editor is read-only.
#[test]
fn syntax_error_is_stu200_and_read_only() {
    let (dir, file) = project_with("format_version = \"1.0\"\n[[devices]\nname = \"x\"\n");
    let error = ProjectDoc::open(&file).unwrap_err();
    assert_eq!(error.code(), "STU200");
    let text = error.to_string();
    let prefix = format!("cannot read '{}': 2:", file.display());
    assert!(text.starts_with(&prefix), "{text}");
    assert_eq!(
        text,
        format!("{prefix}11: unclosed array table, expected `]`")
    );
    let before = fs::read(&file).unwrap();
    let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
    editor.load(Some(dir.path()), Vec::new());
    assert!(editor.doc().is_none());
    assert_eq!(editor.error().map(Error::code), Some("STU200"));
    editor.edit(Instant::now(), |doc| doc.set_stimulus(0, "x", "constant 1"));
    assert!(!editor.can_save());
    assert_eq!(editor.save_blocker().as_deref(), Some("read-only"));
    assert_eq!(fs::read(&file).unwrap(), before);
}

// STU207: a project without a project file.
#[test]
fn no_project_file_is_stu207() {
    let dir = tempfile::tempdir().unwrap();
    let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
    editor.load(Some(dir.path()), Vec::new());
    let error = editor.error().unwrap();
    assert_eq!(error.code(), "STU207");
    assert_eq!(
        error.to_string(),
        format!(
            "no project file (*.lohuwika.toml) in '{}'",
            dir.path().display()
        )
    );
}

// STU205: the file changed on disk after reading; saving is refused and the
// other version stays.
#[test]
fn changed_on_disk_is_not_overwritten() {
    let (_dir, file) = fan_board();
    let mut doc = ProjectDoc::open(&file).unwrap();
    doc.set_param(2, "length", "3 m");
    fs::write(&file, "format_version = \"1.0\"\n").unwrap();
    let error = doc.save().unwrap_err();
    assert_eq!(error.code(), "STU205");
    assert_eq!(
        error.to_string(),
        format!(
            "'{}' changed on disk since it was read; reload it first",
            file.display()
        )
    );
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "format_version = \"1.0\"\n"
    );
}

// ----- R3: sweep and tolerance -----

fn sweep_r1() -> Sweep {
    Sweep {
        param: "rval".to_string(),
        kind: SweepKind::Linear,
        values: Vec::new(),
        start: "1k".to_string(),
        stop: "10k".to_string(),
        step: "1k".to_string(),
    }
}

// C4 (R3): sweep R1 1k..10k in 10 steps gives exactly this entry.
#[test]
fn sweep_entry_text() {
    let (_dir, file) = project_with(&fs::read_to_string(data("sweep/rc.lohuwika.toml")).unwrap());
    let mut doc = ProjectDoc::open(&file).unwrap();
    doc.add_sweep(&sweep_r1()).unwrap();
    assert_eq!(
        doc.text(),
        "# Sweep and tolerance setup of the RC low-pass (studio#020 test data).\n\
         format_version = \"1.0\"\n\
         netlist = \"rc.cir\"\n\
         \n\
         [[sweep]]\n\
         param = \"rval\"\n\
         start = \"1k\"\n\
         stop = \"10k\"\n\
         step = \"1k\"\n"
    );
    assert_eq!(doc.sweeps(), [sweep_r1()]);
}

// R3: another form replaces the keys of the old one; unknown keys stay.
#[test]
fn sweep_form_change_keeps_unknown_keys() {
    let text = "[[sweep]]\nparam = \"rval\"\nstart = 1\nstop = 10\nstep = 1\nnote = \"x\"\n";
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
    let mut sweep = doc.sweeps().remove(0);
    assert_eq!(sweep.kind, SweepKind::Linear);
    assert_eq!(sweep.step, "1");
    sweep.kind = SweepKind::List;
    sweep.values = vec!["1k".to_string(), "2.2k".to_string(), "4700".to_string()];
    doc.set_sweep(0, &sweep);
    assert_eq!(
        doc.text(),
        "[[sweep]]\nparam = \"rval\"\nnote = \"x\"\nvalues = [\"1k\", \"2.2k\", 4700]\n"
    );
    let mut sweep = doc.sweeps().remove(0);
    sweep.kind = SweepKind::Decade;
    sweep.start = "1".to_string();
    sweep.stop = "1k".to_string();
    sweep.step = "5".to_string();
    doc.set_sweep(0, &sweep);
    assert_eq!(
        doc.text(),
        "[[sweep]]\nparam = \"rval\"\nnote = \"x\"\nstart = 1\nstop = \"1k\"\nper_decade = 5\n"
    );
    doc.remove_sweep(0);
    assert_eq!(doc.text(), "");
}

/// A list sweep of `len` with `values`.
fn list_sweep(values: &[&str]) -> Sweep {
    Sweep {
        param: "len".to_string(),
        kind: SweepKind::List,
        values: values.iter().map(|v| v.to_string()).collect(),
        ..Sweep::default()
    }
}

// studio#050 R1: a value with a space is shown in quotes and stays one value
// when the line is edited; the file gets the same strings.
#[test]
fn list_values_with_spaces_stay_one_value() {
    let mut sweep = list_sweep(&["1 k", "2 k"]);
    assert_eq!(sweep.values_text(), "\"1 k\" \"2 k\"");
    sweep.set_values_text(&format!("{} 3", sweep.values_text()));
    assert_eq!(sweep.values, ["1 k", "2 k", "3"]);
    let text = "[[sweep]]\nparam = \"len\"\nvalues = [\"1 k\", \"2 k\"]\n";
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
    let mut read = doc.sweeps().remove(0);
    read.set_values_text(&format!("{} \"4 m\"", read.values_text()));
    doc.set_sweep(0, &read);
    assert_eq!(
        doc.text(),
        "[[sweep]]\nparam = \"len\"\nvalues = [\"1 k\", \"2 k\", \"4 m\"]\n"
    );
}

// studio#050 R2: values without spaces: same line and same split as before.
#[test]
fn list_values_without_spaces_unchanged() {
    let mut sweep = list_sweep(&["1k", "2.2k", "4700"]);
    assert_eq!(sweep.values_text(), "1k 2.2k 4700");
    sweep.set_values_text("  1  2\t3 ");
    assert_eq!(sweep.values, ["1", "2", "3"]);
}

// studio#050 R1 negative: quotes, escapes, an open quote and empty text.
#[test]
fn list_values_quotes_and_limits() {
    let mut sweep = list_sweep(&["a\"b", "", "c\\d"]);
    let line = sweep.values_text();
    assert_eq!(line, r#""a\"b" "" c\d"#);
    sweep.set_values_text(&line);
    assert_eq!(sweep.values, ["a\"b", "", "c\\d"]);
    sweep.set_values_text("1 \"2 k");
    assert_eq!(sweep.values, ["1", "2 k"], "open quote: rest of the line");
    sweep.set_values_text("x\"y z\"w");
    assert_eq!(sweep.values, ["x", "y z", "w"]);
    sweep.set_values_text("   ");
    assert!(sweep.values.is_empty());
}

// studio#056 C1 (R1) negative: values with a line break, a tab or another
// control character and `\` or `"` read back the same from the line; the
// line itself has no control character.
#[test]
fn list_values_with_control_characters_round_trip() {
    let values = [
        "a\nb\\c",
        "a\nb\"c",
        "a b\u{1}\\c",
        "t\tx\r\u{7f}",
        "\u{85}",
    ];
    let mut sweep = list_sweep(&values);
    let line = sweep.values_text();
    assert!(!line.contains(char::is_control), "{line:?}");
    assert_eq!(
        line,
        r#""a\nb\\c" "a\nb\"c" "a b\u0001\\c" "t\tx\r\u007F" "\u0085""#
    );
    sweep.set_values_text(&line);
    assert_eq!(sweep.values, values);
}

// studio#056 C2 (R1) positive: such values in a `[[sweep]]`: an edit of
// another value keeps them byte for byte in the file.
#[test]
fn list_values_with_line_breaks_kept_in_the_file() {
    let text = "[[sweep]]\nparam = \"len\"\nvalues = [\"a\\nb\\\\c\", \"a\\nb\\\"c\", \"a b\\u0001\\\\c\", 1]\n";
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
    let mut sweep = doc.sweeps().remove(0);
    assert_eq!(sweep.values, ["a\nb\\c", "a\nb\"c", "a b\u{1}\\c", "1"]);
    let line = sweep.values_text().replace(" 1", " 2");
    sweep.set_values_text(&line);
    doc.set_sweep(0, &sweep);
    let read = doc.sweeps().remove(0);
    assert_eq!(read.values, ["a\nb\\c", "a\nb\"c", "a b\u{1}\\c", "2"]);
    assert!(doc.text().ends_with(", 2]\n"), "{}", doc.text());
}

// studio#056 C3 (R2) positive: values without control characters: line as
// in studio#050.
#[test]
fn list_values_without_control_characters_as_before() {
    assert_eq!(list_sweep(&["1 k", "2 k"]).values_text(), "\"1 k\" \"2 k\"");
    assert_eq!(list_sweep(&["1k", "2.2k"]).values_text(), "1k 2.2k");
    assert_eq!(
        list_sweep(&["a\"b", "", "c\\d"]).values_text(),
        r#""a\"b" "" c\d"#
    );
}

// R3: Monte Carlo setup with items, read back the same.
#[test]
fn tolerance_text_and_read_back() {
    let (_dir, file) = project_with(&fs::read_to_string(data("sweep/rc.lohuwika.toml")).unwrap());
    let mut doc = ProjectDoc::open(&file).unwrap();
    let tolerance = Tolerance {
        runs: "100".to_string(),
        seed: "1".to_string(),
        worst_case: false,
        items: vec![
            TolItem {
                target: TolTarget::Type,
                name: "r".to_string(),
                percent: "1".to_string(),
                dist: String::new(),
            },
            TolItem {
                target: TolTarget::Element,
                name: "C1".to_string(),
                percent: "20".to_string(),
                dist: "gauss".to_string(),
            },
        ],
    };
    doc.set_tolerance(&tolerance).unwrap();
    assert!(
        doc.text().ends_with(
            "netlist = \"rc.cir\"\n\n[tolerance]\nn = 100\nseed = 1\nitems = [\n  { type = \"r\", percent = 1 },\n  { element = \"C1\", percent = 20, dist = \"gauss\" },\n]\n"
        ),
        "{}",
        doc.text()
    );
    assert_eq!(doc.tolerance(), Some(tolerance.clone()));
    // Worst case instead: n and seed go, wc is written.
    let wc = Tolerance {
        runs: String::new(),
        seed: String::new(),
        worst_case: true,
        items: tolerance.items[..1].to_vec(),
    };
    doc.set_tolerance(&wc).unwrap();
    assert_eq!(doc.tolerance(), Some(wc));
    assert!(
        doc.text()
            .contains("[tolerance]\nitems = [\n  { type = \"r\", percent = 1 },\n]\nwc = true\n"),
        "{}",
        doc.text()
    );
    doc.remove_tolerance();
    assert_eq!(doc.tolerance(), None);
}

// ----- R2: stimulus modes -----

// R2: every mode splits into its fields and joins back to the same text.
#[test]
fn every_mode_round_trips() {
    let texts = [
        ("constant 40", Mode::Constant),
        ("steps 0:1 1.5:0.5", Mode::Steps),
        ("ramp 0 1 1m 2m", Mode::Ramp),
        ("pwl file=meas/run1.csv col=sun", Mode::Pwl),
        ("pwl file=meas/run1.csv", Mode::Pwl),
        ("sine 0 1 1k", Mode::Sine),
        ("sine 0 1 1k 90", Mode::Sine),
        ("profile day_irradiance", Mode::Profile),
        ("random 8 2 1 seed=7", Mode::Random),
    ];
    assert_eq!(Mode::ALL.len(), 7);
    for (text, mode) in texts {
        let form = StimulusForm::parse(text).unwrap();
        assert_eq!(form.mode, mode, "{text}");
        assert_eq!(form.fields.len(), mode.fields().len(), "{text}");
        assert_eq!(form.text(), text);
    }
    // Steps keep a space at the end, so a next pair can be typed.
    let form = StimulusForm::parse("steps 0:1 ").unwrap();
    assert_eq!(form.fields, ["0:1 "]);
    assert_eq!(form.text(), "steps 0:1 ");
    let form = StimulusForm::parse("random 8 2 1 seed=7").unwrap();
    assert_eq!(form.fields, ["8", "2", "1", "7"]);
}

// R2 negative: unknown mode words and too many words are no form.
#[test]
fn unknown_mode_is_no_form() {
    assert_eq!(StimulusForm::parse("mains 230 50"), None);
    assert_eq!(StimulusForm::parse("constant 1 2"), None);
    assert_eq!(StimulusForm::parse("pwl data.csv"), None);
    assert_eq!(StimulusForm::parse(""), None);
    let note = preview("mains 230 50", &PreviewContext::default()).note;
    assert_eq!(note, "No preview: 'mains 230 50' is no stimulus mode");
}

// C2 (R2): sine 1 kHz 1 V: the preview has 1 kHz and 1 V peak within 1 %.
#[test]
fn sine_preview_1khz_1v() {
    let form = StimulusForm {
        mode: Mode::Sine,
        fields: vec!["0".into(), "1".into(), "1k".into(), String::new()],
    };
    assert_eq!(form.text(), "sine 0 1 1k");
    let p = preview(&form.text(), &PreviewContext::default());
    assert!(p.note.is_empty(), "{}", p.note);
    let peak = p.points.iter().map(|q| q.1.abs()).fold(0.0, f64::max);
    assert!((peak - 1.0).abs() <= 0.01, "peak {peak}");
    // Rising zero crossings, linear between the points.
    let rising: Vec<f64> = p
        .points
        .windows(2)
        .filter(|w| w[0].1 < 0.0 && w[1].1 >= 0.0)
        .map(|w| w[0].0 + (w[1].0 - w[0].0) * (-w[0].1) / (w[1].1 - w[0].1))
        .collect();
    assert!(rising.len() >= 2, "{rising:?}");
    let period = (rising[rising.len() - 1] - rising[0]) / (rising.len() - 1) as f64;
    let freq = 1.0 / period;
    assert!((freq - 1000.0).abs() <= 10.0, "frequency {freq}");
    // A wrong amplitude is seen.
    let half = preview("sine 0 0.5 1k", &PreviewContext::default());
    let peak = half.points.iter().map(|q| q.1.abs()).fold(0.0, f64::max);
    assert!((peak - 1.0).abs() > 0.01);
}

// C3 (R2) in the preview: a ramp with negative duration has no curve.
#[test]
fn ramp_preview_and_negative_duration() {
    let p = preview("ramp 0 5 1 2", &PreviewContext::default());
    assert_eq!(p.points, [(0.0, 0.0), (1.0, 0.0), (2.0, 5.0), (2.5, 5.0)]);
    // Before 0 s nothing counts: halfway at 0 s.
    let p = preview("ramp 0 4 -1 1", &PreviewContext::default());
    assert_eq!(p.points, [(0.0, 2.0), (1.0, 4.0), (1.25, 4.0)]);
    let bad = preview("ramp 0 5 1 0", &PreviewContext::default());
    assert!(bad.points.is_empty());
    assert_eq!(
        bad.note,
        "No preview: the end time must be after the start time"
    );
    assert_eq!(
        preview("ramp 0 {x} 1 2", &PreviewContext::default()).note,
        NO_PREVIEW_VALUE
    );
}

// R2: steps hold their value; the drive default comes before the first time.
#[test]
fn steps_preview() {
    let context = PreviewContext {
        default: Some(0.2),
        ..PreviewContext::default()
    };
    let p = preview("steps 1m:1 2m:3", &context);
    assert_eq!(
        p.points,
        [
            (0.0, 0.2),
            (1e-3, 0.2),
            (1e-3, 1.0),
            (2e-3, 1.0),
            (2e-3, 3.0),
            (2.5e-3, 3.0)
        ]
    );
    let p = preview("steps 0:1 1.5:0.5", &PreviewContext::default());
    assert_eq!(p.points, [(0.0, 1.0), (1.5, 1.0), (1.5, 0.5), (1.875, 0.5)]);
    assert_eq!(
        preview("steps 2:1 1:0", &PreviewContext::default()).note,
        "No preview: the times must increase"
    );
}

// studio#052 C1 (R1) negative: steps without a default start at the first
// time; the label names that time, not 0. A pwl file that starts later too.
#[test]
fn range_text_starts_at_the_first_time() {
    let p = preview("steps 1:5 2:6", &PreviewContext::default());
    assert_eq!(p.time_range(), Some((1.0, 2.5)));
    assert_eq!(p.range_text().as_deref(), Some("5 .. 6 | 1 .. 2.5 s"));
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("late.csv"), "time[s],v\n2,1\n3,4\n").unwrap();
    let context = PreviewContext {
        project_dir: dir.path().to_path_buf(),
        ..PreviewContext::default()
    };
    let p = preview("pwl file=late.csv", &context);
    assert_eq!(p.range_text().as_deref(), Some("1 .. 4 | 2 .. 3 s"));
}

// studio#052 C2 (R2) positive: previews from 0 keep their label; no points:
// no label.
#[test]
fn range_text_from_zero_unchanged() {
    let context = PreviewContext::default();
    assert_eq!(
        preview("sine 0 1 1k", &context).range_text().as_deref(),
        Some("-1 .. 1 | 0 .. 0.003 s")
    );
    assert_eq!(
        preview("ramp 0 5 0 1", &context).range_text().as_deref(),
        Some("0 .. 5 | 0 .. 1.25 s")
    );
    assert_eq!(preview("steps 2:1 1:0", &context).range_text(), None);
}

// R2: curve (table) from a measurement file, profile from a library, random
// as a band; missing files give a note.
#[test]
fn table_profile_and_random_previews() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("meas")).unwrap();
    fs::write(
        dir.path().join("meas/run1.csv"),
        "# Source: test\ntime[ms],sun[W/m2],wind[m/s]\n0,100,1\n500,800,2\n1000,600,3\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join("lib/profiles")).unwrap();
    fs::write(
        dir.path().join("lib/profiles/gusty.csv"),
        "time[s],speed[m/s]\n0,8\n10,9\n",
    )
    .unwrap();
    let context = PreviewContext {
        project_dir: dir.path().to_path_buf(),
        libraries: vec![dir.path().join("lib")],
        default: None,
    };
    let p = preview("pwl file=meas/run1.csv col=wind", &context);
    assert_eq!(p.points, [(0.0, 1.0), (0.5, 2.0), (1.0, 3.0)]);
    assert_eq!(p.note, "Values in m/s, as in the file");
    let p = preview("pwl file=meas/run1.csv", &context);
    assert_eq!(p.points[1], (0.5, 800.0));
    assert_eq!(
        preview("pwl file=meas/run1.csv col=rain", &context).note,
        "No preview: no column 'rain'"
    );
    assert!(
        preview("pwl file=missing.csv", &context)
            .note
            .starts_with("No preview: cannot read '")
    );
    let p = preview("profile gusty", &context);
    assert_eq!(p.points, [(0.0, 8.0), (10.0, 9.0)]);
    assert_eq!(
        preview("profile calm", &context).note,
        "No preview: profile 'calm' is in no part library"
    );
    let p = preview("random 8 2 1 seed=7", &context);
    assert_eq!(p.band, Some((6.0, 10.0)));
    assert_eq!(p.points, [(0.0, 8.0), (100.0, 8.0)]);
    assert_eq!(p.note, RANDOM_NOTE);
}

// ----- validator: check-project -----

// R2/R3: problems are placed by key; unknown keys never block saving.
#[test]
fn problem_placement() {
    let p = problem("E0269", "devices[2].stimulus.dim", "ramp: t_end <= t_start");
    assert!(p.is_in("devices[2]"));
    assert!(p.is_in("devices[2].stimulus"));
    assert!(p.is_in("devices[2].stimulus.dim"));
    assert!(!p.is_in("devices[2].stimulus.di"));
    assert!(!p.is_in("devices[1]"));
    assert!(!p.is_in("devices[20]"));
    assert!(p.blocks_save());
    assert_eq!(p.text(), "E0269: ramp: t_end <= t_start");
    assert!(problem("E1534", "sweep[0].step", "x").blocks_save());
    assert!(problem("E1544", "tolerance", "x").blocks_save());
    assert!(!problem("E1500", "devices[0].bar", "unknown key").blocks_save());
    assert!(!problem("E1500", "foo", "unknown key").blocks_save());
    assert!(!problem("E1442", "tests[0].expect[0].probe", "x").blocks_save());
    assert!(!problem("E1012", "", "x").blocks_save());
}

#[test]
fn check_json_is_read() {
    let text = r#"{"project_check_version": "1.0", "project_format": "1.0", "project": "p.lohuwika.toml",
 "errors": [{"code": "E1512", "message": "connector 'J1' has no pin '7' (pins: 1, 2)",
             "file": "p.lohuwika.toml", "line": 8, "key": "devices[0].nodes.p"}]}"#;
    assert_eq!(
        parse_check_json(text).unwrap(),
        [Problem {
            code: "E1512".to_string(),
            message: "connector 'J1' has no pin '7' (pins: 1, 2)".to_string(),
            line: 8,
            key: "devices[0].nodes.p".to_string(),
        }]
    );
    // A newer MINOR with more fields is read.
    let newer = r#"{"project_check_version":"1.3","errors":[],"extra":1}"#;
    assert_eq!(parse_check_json(newer).unwrap(), []);
}

#[test]
fn check_json_wrong_version_or_garbage() {
    let error = parse_check_json(r#"{"project_check_version":"2.0","errors":[]}"#).unwrap_err();
    assert_eq!(error.code(), "STU203");
    assert_eq!(
        error.to_string(),
        "project check version '2.0' is not supported; Studio reads 1.x"
    );
    let error = parse_check_json("check-project: ok").unwrap_err();
    assert_eq!(error.code(), "STU202");
    assert!(
        error
            .to_string()
            .starts_with("lohuwika check-project failed: unreadable answer: ")
    );
    let error = parse_check_json(r#"{"project_check_version":"1.0"}"#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "lohuwika check-project failed: unreadable answer: no errors list"
    );
}

#[test]
fn check_args() {
    let args = check_project_args(
        Path::new("p.lohuwika.toml"),
        &[PathBuf::from("lib1"), PathBuf::from("lib2")],
    );
    assert_eq!(
        args,
        [
            "check-project",
            "p.lohuwika.toml",
            "--library",
            "lib1",
            "--library",
            "lib2",
            "--json"
        ]
    );
}

// The real process: `fake-engine check-project` answers; the check copy is
// gone afterwards and the project file is not changed.
#[test]
fn cli_checker_runs_engine_on_a_copy() {
    let answer = r#"{"project_check_version":"1.0","project_format":"1.0","project":"x","errors":[{"code":"E0269","message":"ramp: t_end <= t_start","file":"x","line":5,"key":"devices[0].stimulus.dim"}]}"#;
    let log = tempfile::tempdir().unwrap();
    let log_file = log.path().join("args.txt");
    let text = format!(
        "fake_check = '{answer}'\nfake_args_log = '{}'\n",
        log_file.display()
    );
    let (dir, file) = project_with(&text);
    let checker = CliProjectChecker::new(Some(PathBuf::from(FAKE)));
    let mut editor = StimulusEditor::new(Arc::new(checker));
    editor.load(Some(dir.path()), vec![PathBuf::from("lib")]);
    editor.wait_for_check(WAIT);
    let problems = match editor.current_check() {
        Some(Ok(problems)) => problems.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].key, "devices[0].stimulus.dim");
    let logged = fs::read_to_string(&log_file).unwrap();
    let words: Vec<&str> = logged.trim_end().split('\t').collect();
    assert_eq!(words[0], "check-project");
    let copy = Path::new(words[1]);
    assert_eq!(copy.parent(), Some(dir.path()));
    let name = copy.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with(CHECK_COPY_PREFIX), "{name}");
    assert!(name.ends_with(".lohuwika.toml"), "{name}");
    assert_eq!(&words[2..], ["--library", "lib", "--json"]);
    assert!(!copy.exists());
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    // Only the project file counts as the project's file.
    assert_eq!(tests_file(dir.path()).unwrap(), Some(file));
}

// A LoHuWiKa without check-project: STU202 with the error line; saving waits.
#[test]
fn cli_checker_old_engine_is_stu202() {
    let (dir, _file) = project_with("fake_old = true\n");
    let checker = CliProjectChecker::new(Some(PathBuf::from(FAKE)));
    let mut editor = StimulusEditor::new(Arc::new(checker));
    editor.load(Some(dir.path()), Vec::new());
    editor.wait_for_check(WAIT);
    let error = match editor.current_check() {
        Some(Err(error)) => error.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(error.code(), "STU202");
    assert_eq!(
        error.to_string(),
        "lohuwika check-project failed: exit code 2: lohuwika: error: unknown command 'check-project'"
    );
    editor.edit(Instant::now(), |doc| {
        doc.add_device("x", "p", &[]).unwrap();
    });
    editor.wait_for_check(WAIT);
    assert!(!editor.can_save());
    assert!(editor.save_blocker().unwrap().starts_with("STU202: "));
}

/// Checker that panics on its first `panics` calls, after it has seen the
/// check copy; later calls answer no problems. Records every copy path.
#[derive(Default)]
struct PanicChecker {
    panics: AtomicUsize,
    copies: Mutex<Vec<PathBuf>>,
}

impl ProjectChecker for PanicChecker {
    fn check(&self, file: &Path, _libraries: &[PathBuf]) -> Result<Vec<Problem>, Error> {
        assert!(file.exists(), "no check copy");
        self.copies.lock().unwrap().push(file.to_path_buf());
        let left = self.panics.load(SeqCst);
        if left > 0 {
            self.panics.store(left - 1, SeqCst);
            panic!("checker failed (test of studio#051)");
        }
        Ok(Vec::new())
    }
}

/// Files in `dir` whose name starts with `CHECK_COPY_PREFIX`.
fn check_copies(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(CHECK_COPY_PREFIX))
        .collect()
}

// studio#051 C1, C2 (R1, R2) negative: a checker that panics gives STU202
// for the current text at once, and its check copy is removed.
#[test]
fn panicking_checker_is_stu202_and_leaves_no_copy() {
    let (dir, _file) = project_with("format_version = \"1.0\"\n");
    let checker = Arc::new(PanicChecker {
        panics: AtomicUsize::new(usize::MAX),
        ..PanicChecker::default()
    });
    let mut editor = StimulusEditor::new(Arc::clone(&checker) as Arc<dyn ProjectChecker>);
    editor.load(Some(dir.path()), Vec::new());
    editor.wait_for_check(WAIT);
    assert!(!editor.is_checking());
    let error = match editor.current_check() {
        Some(Err(error)) => error.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(error.code(), "STU202");
    assert_eq!(
        error.to_string(),
        "lohuwika check-project failed: check stopped unexpectedly"
    );
    assert!(!editor.can_save());
    let copies = checker.copies.lock().unwrap().clone();
    assert_eq!(copies.len(), 1);
    assert!(!copies[0].exists(), "check copy left after a panic");
    assert_eq!(check_copies(dir.path()), Vec::<String>::new());
}

// studio#051 C3 (R3) positive: after a failed check the next edit is checked
// as before: no problems, saving allowed, no copy left.
#[test]
fn check_after_a_panic_works_again() {
    let (dir, _file) = project_with("format_version = \"1.0\"\n");
    let checker = Arc::new(PanicChecker {
        panics: AtomicUsize::new(1),
        ..PanicChecker::default()
    });
    let mut editor = StimulusEditor::new(Arc::clone(&checker) as Arc<dyn ProjectChecker>);
    editor.load(Some(dir.path()), Vec::new());
    editor.wait_for_check(WAIT);
    assert!(matches!(editor.current_check(), Some(Err(_))));
    editor.edit(Instant::now(), |doc| {
        doc.add_device("x", "p", &[]).unwrap();
    });
    editor.wait_for_check(WAIT);
    assert_eq!(editor.current_check(), Some(&Ok(Vec::new())));
    assert!(editor.can_save());
    assert_eq!(checker.copies.lock().unwrap().len(), 2);
    assert_eq!(check_copies(dir.path()), Vec::<String>::new());
}

// The check copy is skipped when Studio looks for the project file.
#[test]
fn check_copy_is_no_project_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".studio-check-1-0.lohuwika.toml"), "").unwrap();
    assert_eq!(tests_file(dir.path()).unwrap(), None);
    fs::write(dir.path().join("a.lohuwika.toml"), "").unwrap();
    assert_eq!(
        tests_file(dir.path()).unwrap(),
        Some(dir.path().join("a.lohuwika.toml"))
    );
}

// ----- editor: save only without field errors -----

// C3 (R2): a field error of the validator disables saving; fixed, saving
// works. An unknown key elsewhere does not block.
#[test]
fn field_error_disables_save() {
    let (dir, file) = fan_board();
    let checker = Arc::new(FakeChecker::default());
    let mut editor = StimulusEditor::new(Arc::clone(&checker) as Arc<dyn ProjectChecker>);
    editor.load(Some(dir.path()), Vec::new());
    editor.wait_for_check(WAIT);
    assert_eq!(editor.save_blocker().as_deref(), Some("no changes"));
    *checker.problems.lock().unwrap() = vec![
        problem("E0269", "devices[2].stimulus.dim", "ramp: t_end <= t_start"),
        problem("E1500", "foo", "unknown key 'foo'"),
    ];
    editor.edit(Instant::now(), |doc| {
        doc.set_stimulus(2, "dim", "ramp 0 1 1 0");
    });
    assert_eq!(editor.save_blocker().as_deref(), Some("checking"));
    editor.wait_for_check(WAIT);
    assert_eq!(editor.save_blocker().as_deref(), Some("1 field error"));
    assert_eq!(
        editor.problems_at("devices[2].stimulus.dim")[0].text(),
        "E0269: ramp: t_end <= t_start"
    );
    assert_eq!(editor.other_problems().len(), 1);
    let before = fs::read(&file).unwrap();
    let error = editor.save().unwrap_err();
    assert_eq!(error.code(), "STU204");
    assert_eq!(fs::read(&file).unwrap(), before);
    // The checked text is the edited one.
    assert!(
        checker
            .texts
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .contains("dim = \"ramp 0 1 1 0\"")
    );
    *checker.problems.lock().unwrap() = vec![problem("E1500", "foo", "unknown key 'foo'")];
    editor.edit(Instant::now(), |doc| {
        doc.set_stimulus(2, "dim", "ramp 0 1 0 1");
    });
    editor.wait_for_check(WAIT);
    assert!(editor.can_save(), "{:?}", editor.save_blocker());
    editor.save().unwrap();
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .contains("dim = \"ramp 0 1 0 1\"")
    );
}

// C9 (R3): a sweep with 0 steps gets the field error of the validator and
// saving is disabled.
#[test]
fn zero_step_sweep_disables_save() {
    let (dir, file) = project_with(&fs::read_to_string(data("sweep/rc.lohuwika.toml")).unwrap());
    let checker = Arc::new(FakeChecker::default());
    *checker.problems.lock().unwrap() = vec![problem(
        "E1534",
        "sweep[0].step",
        "step does not lead from start to stop",
    )];
    let mut editor = StimulusEditor::new(Arc::clone(&checker) as Arc<dyn ProjectChecker>);
    editor.load(Some(dir.path()), Vec::new());
    let mut sweep = sweep_r1();
    sweep.step = "0".to_string();
    editor
        .try_edit(Instant::now(), |doc| doc.add_sweep(&sweep))
        .unwrap();
    editor.wait_for_check(WAIT);
    assert!(!editor.can_save());
    assert_eq!(
        editor.problems_at("sweep[0].step")[0].text(),
        "E1534: step does not lead from start to stop"
    );
    assert!(!fs::read_to_string(&file).unwrap().contains("[[sweep]]"));
}

// ----- with the real engine (LoHuWiKa#335) -----

fn real_engine() -> (CliProjectChecker, Vec<PathBuf>) {
    let bin = std::env::var_os("LOHUWIKA_BIN").expect("LOHUWIKA_BIN");
    let repo = std::env::var_os("LOHUWIKA_REPO").expect("LOHUWIKA_REPO");
    (
        CliProjectChecker::new(Some(PathBuf::from(bin))),
        vec![PathBuf::from(repo).join("library")],
    )
}

fn real_problems(editor: &mut StimulusEditor) -> Vec<Problem> {
    editor.wait_for_check(Duration::from_secs(60));
    match editor.current_check() {
        Some(Ok(problems)) => problems.clone(),
        other => panic!("{other:?}"),
    }
}

// C1, C3, C6 with the real `lohuwika check-project`: the example is clean;
// a ramp with negative duration is E0269 at its field and blocks saving; an
// unknown key is reported and does not block.
#[test]
#[ignore = "needs LOHUWIKA_BIN and LOHUWIKA_REPO (LoHuWiKa with check-project, #335)"]
fn needs_engine_stimulus_field_errors() {
    let (checker, libraries) = real_engine();
    let (dir, file) = fan_board();
    let text = fs::read_to_string(&file).unwrap().replace(
        "netlist = \"board.cir\"",
        "netlist = \"board.cir\"\nfoo = 1",
    );
    fs::write(&file, &text).unwrap();
    let mut editor = StimulusEditor::new(Arc::new(checker));
    editor.load(Some(dir.path()), libraries);
    let problems = real_problems(&mut editor);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].code, "E1500");
    assert_eq!(problems[0].key, "foo");
    editor.edit(Instant::now(), |doc| {
        doc.set_stimulus(2, "dim", "ramp 0 1 1 0")
    });
    let problems = real_problems(&mut editor);
    let at = editor.problems_at("devices[2].stimulus.dim");
    assert_eq!(at.len(), 1, "{problems:?}");
    assert_eq!(at[0].code, "E0269");
    assert!(!editor.can_save());
    editor.edit(Instant::now(), |doc| doc.set_param(2, "length", "3 m"));
    editor.edit(Instant::now(), |doc| {
        doc.set_stimulus(2, "dim", "sine 0.5 0.5 1k")
    });
    let problems = real_problems(&mut editor);
    assert!(problems.iter().all(|p| !p.blocks_save()), "{problems:?}");
    assert!(editor.can_save());
    editor.save().unwrap();
    let saved = fs::read_to_string(&file).unwrap();
    assert!(saved.contains("\nfoo = 1\n"));
    assert!(saved.contains("dim = \"sine 0.5 0.5 1k\""));
}

// C4, C9 with the real engine: the C4 sweep is accepted, 0 steps is E1534.
#[test]
#[ignore = "needs LOHUWIKA_BIN and LOHUWIKA_REPO (LoHuWiKa with check-project, #335)"]
fn needs_engine_sweep_and_tolerance() {
    let (checker, libraries) = real_engine();
    let dir = tempfile::tempdir().unwrap();
    for name in ["rc.cir", "rc.lohuwika.toml"] {
        fs::copy(data(&format!("sweep/{name}")), dir.path().join(name)).unwrap();
    }
    let mut editor = StimulusEditor::new(Arc::new(checker));
    editor.load(Some(dir.path()), libraries);
    editor
        .try_edit(Instant::now(), |doc| doc.add_sweep(&sweep_r1()))
        .unwrap();
    assert_eq!(real_problems(&mut editor), []);
    let mut zero = sweep_r1();
    zero.step = "0".to_string();
    editor.edit(Instant::now(), |doc| doc.set_sweep(0, &zero));
    let problems = real_problems(&mut editor);
    let at = editor.problems_at("sweep[0].step");
    assert_eq!(at.len(), 1, "{problems:?}");
    assert_eq!(at[0].code, "E1534");
    assert!(!editor.can_save());
    // Tolerance instead of the sweep: accepted.
    editor.edit(Instant::now(), |doc| doc.remove_sweep(0));
    editor
        .try_edit(Instant::now(), |doc| {
            doc.set_tolerance(&Tolerance {
                runs: "10".to_string(),
                seed: "1".to_string(),
                worst_case: false,
                items: vec![TolItem {
                    target: TolTarget::Element,
                    name: "C1".to_string(),
                    percent: "20".to_string(),
                    dist: "gauss".to_string(),
                }],
            })
        })
        .unwrap();
    assert_eq!(real_problems(&mut editor), []);
    assert!(editor.can_save());
}

// ----- studio#048: tolerance items in other forms -----

const TOL_HEAD: &str =
    "format_version = \"1.0\"\nnetlist = \"rc.cir\"\n\n[tolerance]\nn = 100\nseed = 1\n";

/// A change of runs, seed and worst case, items as read.
fn changed(doc: &ProjectDoc) -> Tolerance {
    let mut tolerance = doc.tolerance().unwrap();
    tolerance.runs = "200".to_string();
    tolerance.seed = "2".to_string();
    tolerance.worst_case = false;
    tolerance
}

// R1, R3: `[[tolerance.items]]`, `items = { ... }` and an entry that is no
// inline table: every change is refused with STU206 at `tolerance.items`,
// and the text stays byte for byte, also `n` and `seed`. Lost the items
// before studio#048.
#[test]
fn tolerance_items_in_other_forms_are_kept() {
    let forms = [
        "\n[[tolerance.items]]\ntype = \"r\"\npercent = 1\n\n[[tolerance.items]]\nelement = \"C1\"\npercent = 20\n",
        "items = { type = \"r\", percent = 1 }\n",
        "items = [\"x\", { type = \"r\", percent = 1 }]\n",
    ];
    for form in forms {
        let text = format!("{TOL_HEAD}{form}");
        let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), &text).unwrap();
        let tolerance = changed(&doc);
        let error = doc.set_tolerance(&tolerance).unwrap_err();
        assert_eq!(error.code(), "STU206", "{form}");
        assert_eq!(
            error.to_string(),
            "'tolerance.items' has a form the editor does not change; edit it in the file"
        );
        assert_eq!(doc.text(), text, "{form}");
        // Removing all items or adding one is refused the same way.
        let mut more = tolerance.clone();
        more.items.push(TolItem {
            target: TolTarget::Type,
            name: "c".to_string(),
            percent: "5".to_string(),
            dist: String::new(),
        });
        for attempt in [
            Tolerance {
                items: Vec::new(),
                ..tolerance.clone()
            },
            more,
        ] {
            assert_eq!(doc.set_tolerance(&attempt).unwrap_err().code(), "STU206");
            assert_eq!(doc.text(), text, "{form}");
        }
    }
}

// R1 in the editor: the refused edit leaves the document unmodified.
#[test]
fn tolerance_refusal_leaves_editor_unmodified() {
    let text = format!("{TOL_HEAD}\n[[tolerance.items]]\ntype = \"r\"\npercent = 1\n");
    let (dir, file) = project_with(&text);
    let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
    editor.load(Some(dir.path()), Vec::new());
    let tolerance = changed(editor.doc().unwrap());
    let error = editor
        .try_edit(Instant::now(), |doc| doc.set_tolerance(&tolerance))
        .unwrap_err();
    assert_eq!(error.code(), "STU206");
    assert!(!editor.doc().unwrap().is_modified());
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

// R2: items as an array of inline tables: a change of runs and seed changes
// only those lines; items and their unknown keys stay.
#[test]
fn tolerance_inline_items_still_edited() {
    let items = "items = [\n  { type = \"r\", percent = 1, note = \"kept\" },\n  { element = \"C1\", percent = 20, dist = \"gauss\" },\n]\n";
    let text = format!("{TOL_HEAD}{items}");
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), &text).unwrap();
    let tolerance = changed(&doc);
    assert_eq!(tolerance.items.len(), 2);
    doc.set_tolerance(&tolerance).unwrap();
    assert_eq!(
        doc.text(),
        text.replace("n = 100", "n = 200")
            .replace("seed = 1", "seed = 2")
    );
    // No items key at all: written as before.
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), TOL_HEAD).unwrap();
    let tolerance = changed(&doc);
    doc.set_tolerance(&tolerance).unwrap();
    assert_eq!(
        doc.text(),
        TOL_HEAD
            .replace("n = 100", "n = 200")
            .replace("seed = 1", "seed = 2")
    );
}

// R1: `tolerance` itself no table: refused at `tolerance`, text unchanged.
#[test]
fn tolerance_not_a_table_is_refused() {
    let text = "format_version = \"1.0\"\ntolerance = 5\n";
    let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
    let error = doc.set_tolerance(&Tolerance::default()).unwrap_err();
    assert_eq!(error.code(), "STU206");
    assert_eq!(
        error.to_string(),
        "'tolerance' has a form the editor does not change; edit it in the file"
    );
    assert_eq!(doc.text(), text);
}

// ----- studio#049: an empty field before a filled one -----

/// `text` with field `n` cleared.
fn cleared(text: &str, n: usize) -> StimulusForm {
    let mut form = StimulusForm::parse(text).unwrap();
    form.fields[n].clear();
    form
}

// R1: a cleared middle field is a gap; its text is not written. Before
// studio#049 the text `ramp 0 0 1` read back as "to" 0, "start" 1.
#[test]
fn cleared_middle_field_is_a_gap() {
    for (text, n) in [
        ("ramp 0 5 0 1", 1),
        ("ramp 0 5 0 1", 0),
        ("sine 0 1 1k 90", 2),
        ("random 8 2 1 seed=7", 0),
        ("random 8 2 1 seed=7", 1),
    ] {
        assert_eq!(cleared(text, n).gap(), Some(n), "{text} {n}");
    }
    // Two empty fields: the first one is named.
    let mut form = cleared("ramp 0 5 0 1", 2);
    form.fields[1].clear();
    assert_eq!(form.gap(), Some(1));
    // Spaces only count as empty.
    let mut form = StimulusForm::parse("ramp 0 5 0 1").unwrap();
    form.fields[1] = "  ".to_string();
    assert_eq!(form.gap(), Some(1));
}

// R1 negative: empty fields only at the end, or in fields with a key word,
// are no gap; their text reads back to the same fields.
#[test]
fn cleared_last_field_is_no_gap() {
    for (text, n, expected) in [
        ("ramp 0 5 0 1", 3, "ramp 0 5 0"),
        ("sine 0 1 1k 90", 3, "sine 0 1 1k"),
        ("random 8 2 1 seed=7", 2, "random 8 2 seed=7"),
        ("random 8 2 1 seed=7", 3, "random 8 2 1 seed="),
        ("pwl file=a.csv col=sun", 0, "pwl file= col=sun"),
        ("constant 40", 0, "constant"),
    ] {
        let form = cleared(text, n);
        assert_eq!(form.gap(), None, "{text} {n}");
        assert_eq!(form.text(), expected);
        assert_eq!(StimulusForm::parse(expected).unwrap(), form, "{expected}");
    }
    assert_eq!(StimulusForm::new(Mode::Ramp).gap(), None);
    // R2: full forms have no gap.
    for text in ["ramp 0 1 1m 2m", "random 8 2 1 seed=7", "steps 0:1 1.5:0.5"] {
        assert_eq!(StimulusForm::parse(text).unwrap().gap(), None);
    }
}

// ----- studio#054: paths of studio#020 without a test (cleanup 047 F26) -----

mod missing_054 {
    use super::*;
    use studio_core::{PartDrive, backup_path, part_drives, project_libraries_with};

    // R1 negative: `sweep` in another form than [[sweep]] gives no entries;
    // adding one is refused with STU206, and set and remove change nothing.
    #[test]
    fn sweep_in_other_form_is_not_changed() {
        for text in [
            "format_version = \"1.0\"\nsweep = { param = \"x\" }\n",
            "format_version = \"1.0\"\nsweep = [ { param = \"x\", values = [1, 2] } ]\n",
        ] {
            let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
            assert!(doc.sweeps().is_empty(), "{text}");
            let error = doc.add_sweep(&sweep_r1()).unwrap_err();
            assert_eq!(error.code(), "STU206");
            assert_eq!(
                error.to_string(),
                "'sweep' has a form the editor does not change; edit it in the file"
            );
            doc.set_sweep(0, &sweep_r1());
            doc.remove_sweep(0);
            assert_eq!(doc.text(), text);
            assert!(!doc.is_modified());
        }
    }

    // R1 positive: without `sweep`, or with [[sweep]] tables, a sweep is added.
    #[test]
    fn sweep_as_tables_is_added() {
        let text = "format_version = \"1.0\"\n";
        let mut doc = ProjectDoc::parse(Path::new("p.lohuwika.toml"), text).unwrap();
        doc.add_sweep(&sweep_r1()).unwrap();
        doc.add_sweep(&sweep_r1()).unwrap();
        assert_eq!(doc.sweeps(), [sweep_r1(), sweep_r1()]);
        assert_eq!(doc.text().matches("[[sweep]]").count(), 2);
    }

    // R2 negative: a project file that is not UTF-8 is STU201; the editor is
    // read-only and the file stays.
    #[test]
    fn unreadable_project_file_is_stu201() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("p.lohuwika.toml");
        let bytes = b"format_version = \"1.0\"\nname = \"\xff\xfe\"\n";
        fs::write(&file, bytes).unwrap();
        let error = ProjectDoc::open(&file).unwrap_err();
        assert_eq!(error.code(), "STU201");
        assert_eq!(
            error.to_string(),
            format!(
                "cannot read '{}': stream did not contain valid UTF-8",
                file.display()
            )
        );
        let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
        editor.load(Some(dir.path()), Vec::new());
        assert!(editor.doc().is_none());
        assert_eq!(editor.error(), Some(&error));
        assert_eq!(editor.save_blocker().as_deref(), Some("read-only"));
        assert_eq!(fs::read(&file).unwrap(), bytes);
    }

    // R2 positive: the same file as UTF-8 is read.
    #[test]
    fn utf8_project_file_is_read() {
        let (dir, file) = project_with("format_version = \"1.0\"\nname = \"\u{e4}\"\n");
        let doc = ProjectDoc::open(&file).unwrap();
        assert_eq!(doc.text(), "format_version = \"1.0\"\nname = \"\u{e4}\"\n");
        let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
        editor.load(Some(dir.path()), Vec::new());
        assert!(editor.doc().is_some());
        assert_eq!(editor.error(), None);
    }

    /// True when `file` can still be opened for writing, as for root despite
    /// the read-only flag. Opens in append mode and writes nothing.
    fn file_is_writable(file: &Path) -> bool {
        fs::OpenOptions::new().append(true).open(file).is_ok()
    }

    fn set_readonly(file: &Path, on: bool) {
        let mut permissions = fs::metadata(file).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(on);
        fs::set_permissions(file, permissions).unwrap();
    }

    // R2 negative: an IO error at save (read-only file) is STU204. The editor
    // keeps it as its error; the file, the edit and the absent backup stay.
    // R2 positive: writable again, the same edit is saved.
    #[test]
    fn save_io_error_is_stu204_and_keeps_edit() {
        let (dir, file) = fan_board();
        let before = fs::read_to_string(&file).unwrap();
        let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
        editor.load(Some(dir.path()), Vec::new());
        editor.edit(Instant::now(), |doc| doc.set_param(2, "length", "3 m"));
        editor.wait_for_check(WAIT);
        assert!(editor.can_save(), "{:?}", editor.save_blocker());
        set_readonly(&file, true);
        // As root (Docker, many CI runners) a read-only file stays writable;
        // the save error cannot occur there (as studio#023, TC-023-1).
        if file_is_writable(&file) {
            println!("skipped: file writable (root?)");
            set_readonly(&file, false);
            return;
        }
        let result = editor.save();
        set_readonly(&file, false);
        let error = result.unwrap_err();
        assert_eq!(error.code(), "STU204");
        let text = error.to_string();
        let prefix = format!("cannot save '{}': ", file.display());
        assert!(text.starts_with(&prefix), "{text}");
        assert!(text.len() > prefix.len(), "{text}");
        assert_eq!(editor.error(), Some(&error));
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
        assert!(!backup_path(&file).exists());
        let doc = editor.doc().unwrap();
        assert!(doc.is_modified());
        assert!(doc.text().contains("length = \"3 m\""));

        editor.save().unwrap();
        assert_eq!(editor.error(), None);
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("length = \"3 m\"")
        );
        assert_eq!(fs::read_to_string(backup_path(&file)).unwrap(), before);
    }

    // R2 negative: `CliProjectChecker` with a program that does not exist is
    // STU030 with the program; saving waits. R2 positive: with the program
    // (fake-engine) the same project is checked without problems.
    #[test]
    fn cli_checker_missing_program_is_stu030() {
        let (dir, _file) = project_with("format_version = \"1.0\"\n");
        let program = dir.path().join("no-such-lohuwika");
        let checker = CliProjectChecker::new(Some(program.clone()));
        let mut editor = StimulusEditor::new(Arc::new(checker));
        editor.load(Some(dir.path()), Vec::new());
        editor.wait_for_check(WAIT);
        let error = match editor.current_check() {
            Some(Err(error)) => error.clone(),
            other => panic!("{other:?}"),
        };
        assert_eq!(error.code(), "STU030");
        assert_eq!(
            error.to_string(),
            format!(
                "cannot find the LoHuWiKa engine program '{}'. Set its path in Settings or the environment variable LOHUWIKA_BIN",
                program.display()
            )
        );
        editor.edit(Instant::now(), |doc| {
            doc.add_device("x", "p", &[]).unwrap();
        });
        editor.wait_for_check(WAIT);
        assert!(
            editor.save_blocker().unwrap().starts_with("STU030: "),
            "{:?}",
            editor.save_blocker()
        );
        assert_eq!(check_copies(dir.path()), Vec::<String>::new());

        let checker = CliProjectChecker::new(Some(PathBuf::from(FAKE)));
        let mut editor = StimulusEditor::new(Arc::new(checker));
        editor.load(Some(dir.path()), Vec::new());
        editor.wait_for_check(WAIT);
        assert_eq!(editor.current_check(), Some(&Ok(Vec::new())));
    }

    // R3: after STU205, "Reload" reads the file on disk: its text, no
    // changes, no error; then an edit is saved. Negative: before the reload
    // the save stays refused and the other version stays.
    #[test]
    fn reload_after_stu205_reads_the_file() {
        let (dir, file) = fan_board();
        let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
        editor.load(Some(dir.path()), Vec::new());
        editor.edit(Instant::now(), |doc| doc.set_param(2, "length", "3 m"));
        editor.wait_for_check(WAIT);
        let other = "format_version = \"1.0\"\n\n[[devices]]\nname = \"a\"\npart = \"p\"\n";
        fs::write(&file, other).unwrap();
        for _ in 0..2 {
            let error = editor.save().unwrap_err();
            assert_eq!(error.code(), "STU205");
            assert_eq!(editor.error(), Some(&error));
            assert_eq!(fs::read_to_string(&file).unwrap(), other);
        }

        editor.reload();
        assert_eq!(editor.error(), None);
        assert_eq!(editor.project_dir(), Some(dir.path()));
        let doc = editor.doc().unwrap();
        assert_eq!(doc.text(), other);
        assert!(!doc.is_modified());
        assert_eq!(doc.devices().len(), 1);
        editor.wait_for_check(WAIT);
        assert_eq!(editor.save_blocker().as_deref(), Some("no changes"));
        editor.edit(Instant::now(), |doc| doc.set_param(0, "r", "1k"));
        editor.wait_for_check(WAIT);
        editor.save().unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            format!("{other}params = {{ r = \"1k\" }}\n")
        );
    }

    /// Folder with an empty `library.toml` and a part `test_dimmer` with
    /// three drives: `dim` (float default), `level` (integer default) and
    /// `mode` (text default).
    fn write_library(dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("library.toml"), "").unwrap();
        fs::write(
            dir.join("dimmer.toml"),
            "[part]\nid = \"test_dimmer\"\n\n[[pins]]\nname = \"a\"\n\n\
             [[drives]]\nname = \"dim\"\nunit = \"1\"\ndefault = 0.25\n\n\
             [[drives]]\nname = \"level\"\nunit = \"V\"\ndefault = 3\n\n\
             [[drives]]\nname = \"mode\"\ndefault = \"auto\"\n",
        )
        .unwrap();
    }

    // R3 positive: `libraries/` with a `library.toml` is a library, after the
    // installed one next to the program.
    #[test]
    fn project_libraries_finds_own_folder() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("libraries");
        write_library(&own);
        assert_eq!(
            project_libraries_with(dir.path(), None, None, None),
            std::slice::from_ref(&own)
        );
        let install = tempfile::tempdir().unwrap();
        let installed = install.path().join("library");
        fs::create_dir(&installed).unwrap();
        fs::write(installed.join("library.toml"), "").unwrap();
        let program = install.path().join("lohuwika");
        assert_eq!(
            project_libraries_with(dir.path(), Some(&program), None, None),
            [installed.clone(), own.clone()]
        );
        assert_eq!(
            project_libraries_with(dir.path(), None, Some(program.as_os_str()), None),
            [installed, own]
        );
    }

    // R3 negative: `libraries/` without a `library.toml`, a `library.toml`
    // that is a folder, or no folder: no library.
    #[test]
    fn project_libraries_needs_manifest() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            project_libraries_with(dir.path(), None, None, None),
            Vec::<PathBuf>::new()
        );
        let own = dir.path().join("libraries");
        fs::create_dir(&own).unwrap();
        fs::write(own.join("dimmer.toml"), "[part]\nid = \"test_dimmer\"\n").unwrap();
        assert_eq!(
            project_libraries_with(dir.path(), None, None, None),
            Vec::<PathBuf>::new()
        );
        fs::create_dir(own.join("library.toml")).unwrap();
        assert_eq!(
            project_libraries_with(dir.path(), None, None, None),
            Vec::<PathBuf>::new()
        );
    }

    const DIMMER_PROJECT: &str = "format_version = \"1.0\"\n\n\
        [[devices]]\nname = \"lamp\"\npart = \"test_dimmer\"\nnodes = { a = \"n1\" }\n\
        stimulus = { dim = \"steps 1:5 2:6\" }\n\n\
        [[devices]]\nname = \"other\"\npart = \"unknown_part\"\nnodes = { a = \"n2\" }\n\
        stimulus = { dim = \"steps 1:5 2:6\" }\n";

    /// Editor of a project with `libraries/` (see [`write_library`]).
    fn dimmer_editor() -> (tempfile::TempDir, StimulusEditor) {
        let (dir, _file) = project_with(DIMMER_PROJECT);
        write_library(&dir.path().join("libraries"));
        let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
        let libraries = project_libraries_with(dir.path(), None, None, None);
        editor.load(Some(dir.path()), libraries);
        (dir, editor)
    }

    // R4 positive: the drives of the part are read with their defaults; the
    // steps preview starts at the default of the drive, at time 0.
    #[test]
    fn steps_preview_starts_at_part_drive_default() {
        let (dir, editor) = dimmer_editor();
        assert_eq!(
            editor.drives("test_dimmer"),
            [
                PartDrive {
                    name: "dim".to_string(),
                    unit: "1".to_string(),
                    default: Some(0.25),
                },
                PartDrive {
                    name: "level".to_string(),
                    unit: "V".to_string(),
                    default: Some(3.0),
                },
                PartDrive {
                    name: "mode".to_string(),
                    unit: String::new(),
                    default: None,
                },
            ]
        );
        let context = editor.preview_context(0, "dim");
        assert_eq!(context.default, Some(0.25));
        assert_eq!(context.project_dir, dir.path());
        assert_eq!(context.libraries, [dir.path().join("libraries")]);
        let p = preview("steps 1:5 2:6", &context);
        assert_eq!(
            p.points,
            [
                (0.0, 0.25),
                (1.0, 0.25),
                (1.0, 5.0),
                (2.0, 5.0),
                (2.0, 6.0),
                (2.5, 6.0)
            ]
        );
        assert_eq!(p.time_range(), Some((0.0, 2.5)));
        assert_eq!(editor.preview_context(0, "level").default, Some(3.0));
    }

    // R4 negative: no number as default, an unknown drive, an unknown part,
    // no such device or no library: no default; the preview starts at the
    // first step.
    #[test]
    fn steps_preview_without_part_drive_default() {
        let (dir, editor) = dimmer_editor();
        for (index, drive) in [(0, "mode"), (0, "nope"), (1, "dim"), (5, "dim")] {
            let context = editor.preview_context(index, drive);
            assert_eq!(context.default, None, "{index} {drive}");
            let p = preview("steps 1:5 2:6", &context);
            assert_eq!(p.points[0], (1.0, 5.0), "{index} {drive}");
            assert_eq!(p.time_range(), Some((1.0, 2.5)));
        }
        let mut editor = StimulusEditor::new(Arc::new(FakeChecker::default()));
        editor.load(Some(dir.path()), Vec::new());
        assert!(editor.drives("test_dimmer").is_empty());
        assert_eq!(editor.preview_context(0, "dim").default, None);
        assert!(part_drives(&dir.path().join("missing.toml")).is_empty());
        let broken = dir.path().join("broken.toml");
        fs::write(&broken, "[[drives]\nname = \"dim\"\n").unwrap();
        assert!(part_drives(&broken).is_empty());
    }
}
