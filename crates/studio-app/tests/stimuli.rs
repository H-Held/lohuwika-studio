// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the panel "Stimuli" (studio#020). The checker is an
//! in-process fake; `studio-core` tests the file model and the real
//! `lohuwika check-project` (`tests/stimuli.rs`).

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{
    ADD_STIMULUS, App, CANCEL_REMOVE, CONFIRM_REMOVE, NAME_LABEL, RELOAD_STIMULI, REMOVE_DEVICE,
    SAVE_STIMULI, STIMULI_BUTTON, STIMULI_HEADING, StimuliPanel, confirm_remove_text,
    drive_taken_text, gap_text,
};
use studio_core::{
    CaseChecker, CheckOutcome, Error, FolderDialog, Problem, ProjectChecker, RunEvent, RunHandle,
    RunRequest, Runner,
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

/// Answers as `lohuwika check-project` would for the texts of these tests:
/// a ramp with its end before its start is E0269 at that stimulus.
struct RampChecker;

impl ProjectChecker for RampChecker {
    fn check(&self, file: &Path, _libraries: &[PathBuf]) -> Result<Vec<Problem>, Error> {
        let text = fs::read_to_string(file).unwrap();
        Ok(if text.contains("dim = \"ramp 0 1 1 0\"") {
            vec![Problem {
                code: "E0269".to_string(),
                message: "ramp: t_end <= t_start".to_string(),
                line: 23,
                key: "devices[2].stimulus.dim".to_string(),
            }]
        } else {
            Vec::new()
        })
    }
}

const PROJECT_FILE: &str = "fan-board.lohuwika.toml";

fn example() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../studio-core/tests/data/stimuli")
            .join(PROJECT_FILE),
    )
    .unwrap()
}

struct Setup {
    _parent: tempfile::TempDir,
    harness: Harness<'static, App>,
    file: PathBuf,
}

/// Project "Stim" with `text` as its project file; panel "Stimuli" open.
fn setup(text: &str) -> Setup {
    let parent = tempfile::tempdir().unwrap();
    let app = App::new(
        Box::new(FakeDialog {
            answer: Some(parent.path().to_path_buf()),
        }),
        None,
        None,
        Box::new(NoRunner),
    )
    .with_case_checker(Arc::new(NoCheck))
    .with_project_checker(Arc::new(RampChecker));
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.set_size(Vec2::new(1600.0, 1400.0));
    harness.run();
    click(&mut harness, "New project");
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text("Stim");
    harness.run();
    click(&mut harness, "Create");
    let file = parent.path().join("Stim").join(PROJECT_FILE);
    fs::write(&file, text).unwrap();
    click(&mut harness, STIMULI_BUTTON);
    settle(&mut harness);
    Setup {
        _parent: parent,
        harness,
        file,
    }
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    settle(harness);
}

/// Steps frames until no check runs, at most 10 s.
fn settle(harness: &mut Harness<'_, App>) {
    let start = Instant::now();
    harness.run();
    while harness.state().stimuli().editor().is_checking() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "check did not end"
        );
        std::thread::sleep(Duration::from_millis(10));
        harness.step();
    }
    harness.run();
}

fn save_disabled(harness: &Harness<'_, App>) -> bool {
    harness
        .get_by_role_and_label(Role::Button, SAVE_STIMULI)
        .accesskit_node()
        .is_disabled()
}

// C1 (R1): the panel lists every device of the example sidecar.
#[test]
fn panel_lists_all_devices() {
    let s = setup(&example());
    s.harness.get_by_label(STIMULI_HEADING);
    for title in [
        "battery (generic_battery_li_lfp)",
        "fan (generic_fan_4pin)",
        "strip (generic_led_strip)",
    ] {
        s.harness.get_by_label(title);
    }
    assert_eq!(
        s.harness
            .get_all_by_role_and_label(Role::Button, REMOVE_DEVICE)
            .count(),
        3
    );
    // Nothing changed: nothing to save.
    assert!(save_disabled(&s.harness));
    s.harness.get_by_label("save: no changes");
}

// C8 (R1): Remove, then Cancel: the device stays, the file is unchanged.
#[test]
fn cancelled_removal_keeps_device_and_file() {
    let text = example();
    let mut s = setup(&text);
    s.harness
        .get_all_by_role_and_label(Role::Button, REMOVE_DEVICE)
        .nth(1)
        .unwrap()
        .click();
    settle(&mut s.harness);
    s.harness.get_by_label(&confirm_remove_text("fan"));
    click(&mut s.harness, CANCEL_REMOVE);
    assert!(
        s.harness
            .query_by_label(&confirm_remove_text("fan"))
            .is_none()
    );
    s.harness.get_by_label("fan (generic_fan_4pin)");
    assert_eq!(fs::read_to_string(&s.file).unwrap(), text);
    assert!(save_disabled(&s.harness));
    // Confirmed: gone from the list; the file changes only on Save.
    s.harness
        .get_all_by_role_and_label(Role::Button, REMOVE_DEVICE)
        .nth(1)
        .unwrap()
        .click();
    settle(&mut s.harness);
    click(&mut s.harness, CONFIRM_REMOVE);
    assert!(s.harness.query_by_label("fan (generic_fan_4pin)").is_none());
    assert_eq!(fs::read_to_string(&s.file).unwrap(), text);
    assert!(!save_disabled(&s.harness));
    click(&mut s.harness, SAVE_STIMULI);
    let saved = fs::read_to_string(&s.file).unwrap();
    assert!(!saved.contains("generic_fan_4pin"));
    assert!(saved.contains("generic_led_strip"));
}

// C3 (R2): a ramp end before its start gets the validator's field error at
// the stimulus, and Save is disabled; fixed, Save works.
#[test]
fn field_error_shown_and_save_disabled() {
    let text = example().replace("\"steps 0:1 1.5:0.5\"", "\"ramp 0 1 1 2\"");
    let mut s = setup(&text);
    let field = s
        .harness
        .get_by_role_and_label(Role::TextInput, "end time (s)");
    field.focus();
    field.set_text_value_accesskit("0");
    settle(&mut s.harness);
    s.harness.get_by_label("E0269: ramp: t_end <= t_start");
    s.harness.get_by_label("save: 1 field error");
    assert!(save_disabled(&s.harness));
    s.harness
        .get_by_label("No preview: the end time must be after the start time");
    assert_eq!(fs::read_to_string(&s.file).unwrap(), text);
    let field = s
        .harness
        .get_by_role_and_label(Role::TextInput, "end time (s)");
    field.focus();
    field.set_text_value_accesskit("3");
    settle(&mut s.harness);
    assert!(
        s.harness
            .query_by_label("E0269: ramp: t_end <= t_start")
            .is_none()
    );
    assert!(!save_disabled(&s.harness));
    click(&mut s.harness, SAVE_STIMULI);
    assert_eq!(
        fs::read_to_string(&s.file).unwrap(),
        text.replace("\"ramp 0 1 1 2\"", "\"ramp 0 1 1 3\"")
    );
}

// C2 (R2): the sine preview shows its range, 1 V peak over 3 periods of 1 kHz.
#[test]
fn sine_preview_range() {
    let text = example().replace("\"steps 0:1 1.5:0.5\"", "\"sine 0 1 1k\"");
    let s = setup(&text);
    s.harness.get_by_label("-1 .. 1 | 0 .. 0.003 s");
}

// studio#052 C1 (R1): steps that start at 1 s: the label starts at 1 s too.
#[test]
fn steps_preview_label_starts_at_first_time() {
    let text = example().replace("\"steps 0:1 1.5:0.5\"", "\"steps 1:5 2:6\"");
    let s = setup(&text);
    s.harness.get_by_label("5 .. 6 | 1 .. 2.5 s");
    assert!(s.harness.query_by_label("5 .. 6 | 0 .. 2.5 s").is_none());
}

/// Sets the "values" field of the only list sweep to `text` and saves.
fn edit_values(s: &mut Setup, text: &str) {
    let field = s.harness.get_by_role_and_label(Role::TextInput, "values");
    field.focus();
    field.set_text_value_accesskit(text);
    settle(&mut s.harness);
    click(&mut s.harness, SAVE_STIMULI);
}

/// Text of the "values" field.
fn values_field(s: &Setup) -> String {
    s.harness
        .get_by_role_and_label(Role::TextInput, "values")
        .value()
        .unwrap_or_default()
}

// studio#050 C1 (R1): string values with a space are shown in quotes; a new
// value added to the line keeps the old ones as they were.
#[test]
fn list_sweep_values_with_spaces_kept() {
    let sweep = "\n[[sweep]]\nparam = \"len\"\nvalues = [\"1 k\", \"2 k\"]\n";
    let text = format!("{}{sweep}", example());
    let mut s = setup(&text);
    let shown = values_field(&s);
    assert_eq!(shown, "\"1 k\" \"2 k\"");
    edit_values(&mut s, &format!("{shown} \"3 k\""));
    assert_eq!(
        fs::read_to_string(&s.file).unwrap(),
        text.replace("[\"1 k\", \"2 k\"]", "[\"1 k\", \"2 k\", \"3 k\"]")
    );
}

// studio#050 C2 (R2): values without spaces: shown and split as before.
#[test]
fn list_sweep_values_without_spaces_unchanged() {
    let sweep = "\n[[sweep]]\nparam = \"len\"\nvalues = [1, 2, 3]\n";
    let text = format!("{}{sweep}", example());
    let mut s = setup(&text);
    assert_eq!(values_field(&s), "1 2 3");
    edit_values(&mut s, "1 4 3");
    assert_eq!(
        fs::read_to_string(&s.file).unwrap(),
        text.replace("[1, 2, 3]", "[1, 4, 3]")
    );
}

// C7: a sidecar with a syntax error shows STU200; the editor is read-only.
#[test]
fn syntax_error_is_read_only() {
    let text = "format_version = \"1.0\"\n[[devices]\nname = \"x\"\n";
    let s = setup(text);
    let file = s.file.display().to_string();
    s.harness.get_by_label(&format!(
        "error STU200: cannot read '{file}': 2:11: unclosed array table, expected `]`"
    ));
    assert!(
        s.harness
            .query_by_role_and_label(Role::Button, REMOVE_DEVICE)
            .is_none()
    );
    assert!(save_disabled(&s.harness));
    s.harness.get_by_label("save: read-only");
    assert_eq!(fs::read_to_string(&s.file).unwrap(), text);
}

/// Text of the project file in the editor (unsaved edits included).
fn doc_text(harness: &Harness<'_, App>) -> String {
    harness.state().stimuli().editor().doc().unwrap().text()
}

fn set_field(harness: &mut Harness<'_, App>, label: &str, value: &str) {
    let field = harness.get_by_role_and_label(Role::TextInput, label);
    field.focus();
    field.set_text_value_accesskit(value);
    settle(harness);
}

// studio#049 R1: clearing "to" of a ramp keeps the other values in their
// fields; the file text waits until "to" is filled again. Before, the text
// became `ramp 0 0 1` (start time moved into "to").
#[test]
fn cleared_middle_field_keeps_other_values() {
    let text = example().replace("\"steps 0:1 1.5:0.5\"", "\"ramp 0 5 0 1\"");
    let mut s = setup(&text);
    set_field(&mut s.harness, "to", "");
    assert_eq!(doc_text(&s.harness), text);
    s.harness.get_by_label(&gap_text("to", "ramp 0 5 0 1"));
    let value = |h: &Harness<'_, App>, label: &str| {
        h.get_by_role_and_label(Role::TextInput, label)
            .accesskit_node()
            .value()
            .unwrap_or_default()
    };
    assert_eq!(value(&s.harness, "to"), "");
    assert_eq!(value(&s.harness, "start time (s)"), "0");
    assert_eq!(value(&s.harness, "end time (s)"), "1");
    set_field(&mut s.harness, "to", "7");
    assert_eq!(
        doc_text(&s.harness),
        text.replace("\"ramp 0 5 0 1\"", "\"ramp 0 7 0 1\"")
    );
    assert!(
        s.harness
            .query_by_label(&gap_text("to", "ramp 0 7 0 1"))
            .is_none()
    );
}

// studio#049 R1 negative: clearing the last field writes at once, no note.
#[test]
fn cleared_last_field_is_written() {
    let text = example().replace("\"steps 0:1 1.5:0.5\"", "\"sine 0 1 1k 90\"");
    let mut s = setup(&text);
    set_field(&mut s.harness, "phase (deg, optional)", "");
    assert_eq!(
        doc_text(&s.harness),
        text.replace("\"sine 0 1 1k 90\"", "\"sine 0 1 1k\"")
    );
    assert!(
        s.harness
            .query_by_label(&gap_text("phase (deg, optional)", "sine 0 1 1k 90"))
            .is_none()
    );
}

// studio#049 (same cause, found by studio#050): the sweep "values" line keeps
// a space typed at the end while it has focus, so the next value can be
// typed; the document gets the values at once.
#[test]
fn typed_separator_stays_while_field_has_focus() {
    let text = format!("{}\n[[sweep]]\nparam = \"x\"\nvalues = [1, 2]\n", example());
    let mut s = setup(&text);
    let value = |h: &Harness<'_, App>| {
        h.get_by_role_and_label(Role::TextInput, "values")
            .accesskit_node()
            .value()
            .unwrap_or_default()
    };
    assert_eq!(value(&s.harness), "1 2");
    set_field(&mut s.harness, "values", "1 2 ");
    assert_eq!(value(&s.harness), "1 2 ");
    assert!(doc_text(&s.harness).ends_with("values = [1, 2]\n"));
    set_field(&mut s.harness, "values", "1 2 3");
    assert_eq!(value(&s.harness), "1 2 3");
    assert!(doc_text(&s.harness).ends_with("values = [1, 2, 3]\n"));
    // Negative: without focus the field shows the document again.
    set_field(&mut s.harness, "values", "1 2 3 ");
    s.harness
        .get_by_role_and_label(Role::TextInput, "param")
        .focus();
    settle(&mut s.harness);
    assert_eq!(value(&s.harness), "1 2 3");
}

/// Types `drive` into the "drive" field of device `n` (0 battery, 1 fan,
/// 2 strip).
fn type_drive(harness: &mut Harness<'_, App>, n: usize, drive: &str) {
    let field = harness
        .get_all_by_role_and_label(Role::TextInput, "drive")
        .nth(n)
        .unwrap();
    field.focus();
    field.set_text_value_accesskit(drive);
    settle(harness);
}

fn add_stimulus_disabled(harness: &Harness<'_, App>, n: usize) -> bool {
    harness
        .get_all_by_role_and_label(Role::Button, ADD_STIMULUS)
        .nth(n)
        .unwrap()
        .accesskit_node()
        .is_disabled()
}

// studio#053 R1: "Add stimulus" for a drive that has a stimulus is disabled
// with a note; a click changes nothing. Before, it replaced the stimulus
// with `constant 0`.
#[test]
fn add_stimulus_keeps_existing_stimulus() {
    let text = example();
    let mut s = setup(&text);
    type_drive(&mut s.harness, 2, "dim");
    assert!(add_stimulus_disabled(&s.harness, 2));
    s.harness.get_by_label(&drive_taken_text("dim"));
    s.harness
        .get_all_by_role_and_label(Role::Button, ADD_STIMULUS)
        .nth(2)
        .unwrap()
        .click();
    settle(&mut s.harness);
    assert_eq!(doc_text(&s.harness), text);
    assert!(save_disabled(&s.harness));
}

// studio#053 R2 (and R1 negative): a drive without a stimulus is added as
// before, also on a device that has another stimulus; no note.
#[test]
fn add_stimulus_for_free_drive() {
    let text = example();
    let mut s = setup(&text);
    type_drive(&mut s.harness, 1, "pwm");
    assert!(!add_stimulus_disabled(&s.harness, 1));
    assert!(s.harness.query_by_label(&drive_taken_text("pwm")).is_none());
    s.harness
        .get_all_by_role_and_label(Role::Button, ADD_STIMULUS)
        .nth(1)
        .unwrap()
        .click();
    settle(&mut s.harness);
    assert!(doc_text(&s.harness).contains("stimulus = { pwm = \"constant 0\" }"));
    type_drive(&mut s.harness, 2, "dim2");
    assert!(!add_stimulus_disabled(&s.harness, 2));
    s.harness
        .get_all_by_role_and_label(Role::Button, ADD_STIMULUS)
        .nth(2)
        .unwrap()
        .click();
    settle(&mut s.harness);
    assert!(doc_text(&s.harness).contains("dim = \"steps 0:1 1.5:0.5\", dim2 = \"constant 0\""));
}

// ----- studio#054 R5: "Add stimulus" pre-filled (cleanup 047 F26) -----

mod missing_054 {
    use super::*;

    const DIMMER_PROJECT: &str = "format_version = \"1.0\"\n\n\
        [[devices]]\nname = \"lamp\"\npart = \"test_dimmer\"\nnodes = { a = \"n1\" }\n\
        stimulus = { dim = \"steps 0:1 1.5:0.5\" }\n\n\
        [[devices]]\nname = \"full\"\npart = \"test_dimmer\"\nnodes = { a = \"n2\" }\n\
        stimulus = { dim = \"constant 1\", level = \"constant 2\", mode = \"constant 0\" }\n\n\
        [[devices]]\nname = \"other\"\npart = \"unknown_part\"\nnodes = { a = \"n3\" }\n";

    /// Project with `libraries/`: part `test_dimmer` with the drives `dim`,
    /// `level` and `mode`. The panel is opened again, so it finds the library.
    fn dimmer_setup() -> Setup {
        let mut s = setup(DIMMER_PROJECT);
        let own = s.file.parent().unwrap().join("libraries");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("library.toml"), "").unwrap();
        fs::write(
            own.join("dimmer.toml"),
            "[part]\nid = \"test_dimmer\"\n\n[[pins]]\nname = \"a\"\n\n\
             [[drives]]\nname = \"dim\"\ndefault = 0\n\n\
             [[drives]]\nname = \"level\"\ndefault = 0\n\n\
             [[drives]]\nname = \"mode\"\ndefault = 0\n",
        )
        .unwrap();
        click(&mut s.harness, STIMULI_BUTTON);
        click(&mut s.harness, STIMULI_BUTTON);
        assert!(
            s.harness
                .state()
                .stimuli()
                .editor()
                .part("test_dimmer")
                .is_some()
        );
        s
    }

    /// Text of the "drive" field of device `n`.
    fn drive_field(harness: &Harness<'_, App>, n: usize) -> String {
        harness
            .get_all_by_role_and_label(Role::TextInput, "drive")
            .nth(n)
            .unwrap()
            .value()
            .unwrap_or_default()
    }

    // R5 positive: the field holds the first drive of the part without a
    // stimulus (`level`, not `dim`); after "Add stimulus" the next one.
    #[test]
    fn add_stimulus_prefilled_with_first_free_drive() {
        let mut s = dimmer_setup();
        assert_eq!(drive_field(&s.harness, 0), "level");
        assert!(!add_stimulus_disabled(&s.harness, 0));
        s.harness
            .get_all_by_role_and_label(Role::Button, ADD_STIMULUS)
            .next()
            .unwrap()
            .click();
        settle(&mut s.harness);
        assert!(
            doc_text(&s.harness)
                .contains("stimulus = { dim = \"steps 0:1 1.5:0.5\", level = \"constant 0\" }")
        );
        assert_eq!(drive_field(&s.harness, 0), "mode");
    }

    // R5 negative: every drive has a stimulus, or the part is unknown: the
    // field stays empty and "Add stimulus" is disabled; nothing is written.
    #[test]
    fn add_stimulus_empty_without_free_drive() {
        let s = dimmer_setup();
        for n in [1, 2] {
            assert_eq!(drive_field(&s.harness, n), "", "device {n}");
            assert!(add_stimulus_disabled(&s.harness, n), "device {n}");
        }
        assert_eq!(doc_text(&s.harness), DIMMER_PROJECT);
        assert!(save_disabled(&s.harness));
    }
}

// ----- studio#057: drafts belong to one device of one document -----

/// Two devices `a` and `b`, both with `vin = "ramp 0 5 0 1"`.
const TWO_RAMPS: &str = "format_version = \"1.0\"\nnetlist = \"board.cir\"\n\n[[devices]]\nname = \"a\"\npart = \"p\"\nstimulus = { vin = \"ramp 0 5 0 1\" }\n\n[[devices]]\nname = \"b\"\npart = \"p\"\nstimulus = { vin = \"ramp 0 5 0 1\" }\n";

struct PanelState {
    panel: StimuliPanel,
    dir: PathBuf,
}

/// The panel alone, open on `dir`; `dir` can change between frames.
fn panel_harness(dir: &Path) -> Harness<'static, PanelState> {
    let mut panel = StimuliPanel::new(None);
    panel.set_checker(Arc::new(RampChecker));
    panel.toggle(Some(dir));
    let state = PanelState {
        panel,
        dir: dir.to_path_buf(),
    };
    let mut harness = Harness::new_ui_state(
        |ui, s: &mut PanelState| {
            let dir = s.dir.clone();
            s.panel.update(ui.ctx(), Some(&dir));
            s.panel.show(ui);
        },
        state,
    );
    harness.set_size(Vec2::new(1600.0, 1400.0));
    panel_settle(&mut harness);
    harness
}

fn panel_settle(harness: &mut Harness<'_, PanelState>) {
    let start = Instant::now();
    harness.run();
    while harness.state().panel.editor().is_checking() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "check did not end"
        );
        std::thread::sleep(Duration::from_millis(10));
        harness.step();
    }
    harness.run();
}

/// Project folder with `TWO_RAMPS` as its project file.
fn two_ramps() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("two.lohuwika.toml"), TWO_RAMPS).unwrap();
    dir
}

/// Values of all fields labelled `label`, in device order.
fn values(harness: &Harness<'_, PanelState>, label: &str) -> Vec<String> {
    harness
        .get_all_by_role_and_label(Role::TextInput, label)
        .map(|n| n.accesskit_node().value().unwrap_or_default())
        .collect()
}

/// Clears "from" of device `n`: a draft with a gap.
fn clear_from(harness: &mut Harness<'_, PanelState>, n: usize) {
    let field = harness
        .get_all_by_role_and_label(Role::TextInput, "from")
        .nth(n)
        .unwrap();
    field.focus();
    field.set_text_value_accesskit("");
    panel_settle(harness);
}

fn panel_click(harness: &mut Harness<'_, PanelState>, label: &str, n: usize) {
    harness
        .get_all_by_role_and_label(Role::Button, label)
        .nth(n)
        .unwrap()
        .click();
    panel_settle(harness);
}

fn gap_notes(harness: &Harness<'_, PanelState>) -> usize {
    harness
        .query_all_by_label(&gap_text("from", "ramp 0 5 0 1"))
        .count()
}

// R1: removing the device of a draft drops it; the next device (now at its
// index, same drive and text) shows its own values. Before studio#057 it
// showed the draft of the removed device.
#[test]
fn draft_dropped_with_its_device() {
    let dir = two_ramps();
    let mut h = panel_harness(dir.path());
    clear_from(&mut h, 0);
    assert_eq!(values(&h, "from"), ["", "0"]);
    assert_eq!(gap_notes(&h), 1);
    panel_click(&mut h, REMOVE_DEVICE, 0);
    panel_click(&mut h, CONFIRM_REMOVE, 0);
    assert_eq!(values(&h, "name"), ["b"]);
    assert_eq!(values(&h, "from"), ["0"]);
    assert_eq!(gap_notes(&h), 0);
}

// R1 negative, R2: removing another device keeps the draft with its device,
// also when the device moves to a lower index.
#[test]
fn draft_moves_with_its_device() {
    let dir = two_ramps();
    let mut h = panel_harness(dir.path());
    clear_from(&mut h, 1);
    panel_click(&mut h, REMOVE_DEVICE, 0);
    panel_click(&mut h, CONFIRM_REMOVE, 0);
    assert_eq!(values(&h, "name"), ["b"]);
    assert_eq!(values(&h, "from"), [""]);
    assert_eq!(gap_notes(&h), 1);
}

// R1: "Reload" and another project drop the draft.
#[test]
fn draft_dropped_on_reload_and_other_project() {
    let dir = two_ramps();
    let mut h = panel_harness(dir.path());
    clear_from(&mut h, 0);
    panel_click(&mut h, RELOAD_STIMULI, 0);
    assert_eq!(values(&h, "from"), ["0", "0"]);
    assert_eq!(gap_notes(&h), 0);
    clear_from(&mut h, 0);
    let other = two_ramps();
    h.state_mut().dir = other.path().to_path_buf();
    panel_settle(&mut h);
    assert_eq!(h.state().panel.editor().project_dir(), Some(other.path()));
    assert_eq!(values(&h, "from"), ["0", "0"]);
    assert_eq!(gap_notes(&h), 0);
}

// R2: the draft stays while other fields of the project are edited.
#[test]
fn draft_stays_while_other_fields_change() {
    let dir = two_ramps();
    let mut h = panel_harness(dir.path());
    clear_from(&mut h, 0);
    let field = h
        .get_all_by_role_and_label(Role::TextInput, "to")
        .nth(1)
        .unwrap();
    field.focus();
    field.set_text_value_accesskit("6");
    panel_settle(&mut h);
    assert_eq!(values(&h, "from"), ["", "0"]);
    assert_eq!(values(&h, "to"), ["5", "6"]);
    assert_eq!(gap_notes(&h), 1);
}

// ----- studio#061: the "drive" field belongs to one device of one document -----

mod drive_field_061 {
    use super::*;

    /// Types `text` into the "drive" field of device `n`.
    fn type_drive(harness: &mut Harness<'_, PanelState>, n: usize, text: &str) {
        let field = harness
            .get_all_by_role_and_label(Role::TextInput, "drive")
            .nth(n)
            .unwrap();
        field.focus();
        field.set_text_value_accesskit(text);
        panel_settle(harness);
    }

    fn remove_device(harness: &mut Harness<'_, PanelState>, n: usize) {
        panel_click(harness, REMOVE_DEVICE, n);
        panel_click(harness, CONFIRM_REMOVE, 0);
    }

    /// Project folder: device `a` of part `p_one` (drive `x`), device `b`
    /// of part `p_two` (drive `y`), with both parts in `libraries/`.
    fn two_parts() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("two.lohuwika.toml"),
            "format_version = \"1.0\"\nnetlist = \"board.cir\"\n\n\
             [[devices]]\nname = \"a\"\npart = \"p_one\"\n\n\
             [[devices]]\nname = \"b\"\npart = \"p_two\"\n",
        )
        .unwrap();
        let own = dir.path().join("libraries");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("library.toml"), "").unwrap();
        for (part, drive) in [("p_one", "x"), ("p_two", "y")] {
            fs::write(
                own.join(format!("{part}.toml")),
                format!(
                    "[part]\nid = \"{part}\"\n\n[[pins]]\nname = \"a\"\n\n\
                     [[drives]]\nname = \"{drive}\"\ndefault = 0\n"
                ),
            )
            .unwrap();
        }
        dir
    }

    // C1 (R1) negative: the typed name of a removed device is not shown at
    // the next device. Before studio#061: `["foo"]`.
    #[test]
    fn typed_drive_dropped_with_its_device() {
        let dir = two_ramps();
        let mut h = panel_harness(dir.path());
        type_drive(&mut h, 0, "foo");
        assert_eq!(values(&h, "drive"), ["foo", ""]);
        remove_device(&mut h, 0);
        assert_eq!(values(&h, "name"), ["b"]);
        assert_eq!(values(&h, "drive"), [""]);
    }

    // C2 (R1) negative: after a removal, every device is pre-filled with a
    // drive of its own part, and "Add stimulus" adds that drive. Before
    // studio#061: `b` showed `x`, the drive of `a`.
    #[test]
    fn prefilled_drive_of_own_part_after_removal() {
        let dir = two_parts();
        let mut h = panel_harness(dir.path());
        assert_eq!(values(&h, "drive"), ["x", "y"]);
        remove_device(&mut h, 0);
        assert_eq!(values(&h, "name"), ["b"]);
        assert_eq!(values(&h, "drive"), ["y"]);
        panel_click(&mut h, ADD_STIMULUS, 0);
        let text = h.state().panel.editor().doc().unwrap().text();
        assert!(text.contains("stimulus = { y = \"constant 0\" }"), "{text}");
        assert!(!text.contains("x = "), "{text}");
    }

    // C3 (R1) negative: "Reload" and another project drop typed names; the
    // fields are pre-filled again for their own parts.
    #[test]
    fn typed_drive_dropped_on_reload_and_other_project() {
        let dir = two_parts();
        let mut h = panel_harness(dir.path());
        type_drive(&mut h, 1, "foo");
        assert_eq!(values(&h, "drive"), ["x", "foo"]);
        panel_click(&mut h, RELOAD_STIMULI, 0);
        assert_eq!(values(&h, "drive"), ["x", "y"]);
        type_drive(&mut h, 0, "foo");
        let other = two_ramps();
        h.state_mut().dir = other.path().to_path_buf();
        panel_settle(&mut h);
        assert_eq!(h.state().panel.editor().project_dir(), Some(other.path()));
        assert_eq!(values(&h, "drive"), ["", ""]);
    }

    // C4 (R2) positive: the typed name of a later device moves with it when
    // an earlier device is removed.
    #[test]
    fn typed_drive_moves_with_its_device() {
        let dir = two_ramps();
        let mut h = panel_harness(dir.path());
        type_drive(&mut h, 1, "bar");
        remove_device(&mut h, 0);
        assert_eq!(values(&h, "name"), ["b"]);
        assert_eq!(values(&h, "drive"), ["bar"]);
    }

    // C5 (R2) positive: the typed name stays while other fields change.
    #[test]
    fn typed_drive_stays_while_other_fields_change() {
        let dir = two_ramps();
        let mut h = panel_harness(dir.path());
        type_drive(&mut h, 0, "foo");
        let field = h
            .get_all_by_role_and_label(Role::TextInput, "to")
            .nth(1)
            .unwrap();
        field.focus();
        field.set_text_value_accesskit("6");
        panel_settle(&mut h);
        assert_eq!(values(&h, "to"), ["5", "6"]);
        assert_eq!(values(&h, "drive"), ["foo", ""]);
    }
}
