// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! GUI tests of the library panel and part editor (studio#018).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use lohuwika_studio::{App, ENGINE_LABEL, FOLDER_LABEL, LIBRARY_BUTTON, SEARCH_LABEL};
use studio_core::{
    CliChecker, CliRunner, Diagnostic, Error, FolderDialog, LIBCHECK_PROGRAM, LIBRARY_MANIFEST,
    LOHUWIKA_BIN_ENV, PartChecker, Settings, backup_path, find_installed_library, find_libcheck,
};

const RESISTOR: &str = r#"format_version = "0.1"

[part]
id = "generic_resistor"
name = "Resistor"
category = "passive/resistor"
description = "Linear resistor"
license = "CC-BY-4.0"

[[pins]]
name = "p"
role = "analog"

[[pins]]
name = "n"
role = "analog"

[[parameters]]
name = "resistance"
type = "real"
unit = "Ohm"
default = "1 kOhm"
min = "1 uOhm"
description = "Resistance at 25 degC"

[[parameters]]
name = "tc1"
type = "real"
unit = "1/K"
default = 0
description = "Linear temperature coefficient"

[[parameters]]
name = "label"
type = "string"
default = "R"

[model]
kind = "primitive"
element = "R"
nodes = ["p", "n"]
"#;

const RGB_LED: &str = r#"format_version = "0.1"

[part]
id = "generic_rgb_led_addressable"
name = "Addressable RGB LED"
category = "load/led"
description = "Serial RGB LED"
compatible = ["WS2812B"]
license = "CC-BY-4.0"

[[pins]]
name = "vdd"
role = "power"
"#;

const CAPACITOR: &str = r#"format_version = "0.1"

[part]
id = "generic_capacitor"
name = "Capacitor"
category = "passive/capacitor"
description = "Ideal capacitor"
license = "CC0-1.0"

[[pins]]
name = "p"
role = "analog"
"#;

const LOAD: &str = r#"format_version = "0.1"

[part]
id = "generic_load_custom"
name = "Custom load"
category = "load/template"
description = "Load with a curve"
license = "CC-BY-4.0"

[[pins]]
name = "p"
role = "power"

[[curves]]
name = "current_vs_voltage"
file = "data/iv.csv"
x = "voltage"
y = "current"
x_unit = "V"
y_unit = "A"
"#;

struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

/// Gives `E0033` for every line `default = -...`, like `lohuwika-libcheck`.
struct FakeChecker;

impl PartChecker for FakeChecker {
    fn check(&self, file: &Path) -> Result<Vec<Diagnostic>, Error> {
        let text = fs::read_to_string(file).map_err(|error| Error::LibcheckFailed {
            reason: error.to_string(),
        })?;
        Ok(text
            .lines()
            .enumerate()
            .filter(|(_, line)| line.starts_with("default = -"))
            .map(|(index, _)| Diagnostic {
                code: "E0033".to_string(),
                severity: "error".to_string(),
                message: "`default` is outside the limits".to_string(),
                line: u32::try_from(index + 1).unwrap_or(u32::MAX),
                hint: String::new(),
            })
            .collect())
    }
}

/// Like [`FakeChecker`], but every check waits until [`Gate::open`].
/// Makes a check result arrive at a chosen moment (studio#027).
#[derive(Default)]
struct Gate {
    open: AtomicBool,
    done: AtomicUsize,
}

struct GatedChecker(Arc<Gate>);

impl PartChecker for GatedChecker {
    fn check(&self, file: &Path) -> Result<Vec<Diagnostic>, Error> {
        while !self.0.open.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        let result = FakeChecker.check(file);
        self.0.done.fetch_add(1, Ordering::SeqCst);
        result
    }
}

impl Gate {
    /// Lets the checks finish; returns when the first one is done.
    fn open(&self) {
        self.open.store(true, Ordering::SeqCst);
        let start = Instant::now();
        while self.done.load(Ordering::SeqCst) == 0 {
            assert!(start.elapsed() < Duration::from_secs(10), "check not done");
            std::thread::sleep(Duration::from_millis(1));
        }
        // The thread removes its temporary folder, then sends the result.
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[track_caller]
fn write(path: &Path, text: &str) {
    let result = match path.parent() {
        Some(parent) => fs::create_dir_all(parent).and_then(|()| fs::write(path, text)),
        None => fs::write(path, text),
    };
    if let Err(error) = result {
        unreachable!("cannot write '{}': {error}", path.display());
    }
}

fn library(dir: &Path) {
    write(&dir.join("passive").join("generic_resistor.toml"), RESISTOR);
    write(&dir.join("passive/generic_capacitor.toml"), CAPACITOR);
    write(&dir.join("loads/generic_rgb_led_addressable.toml"), RGB_LED);
    write(&dir.join("loads/generic_load_custom.toml"), LOAD);
    write(
        &dir.join("loads/data/iv.csv"),
        "voltage,current\nV,A\n0,0\n1,0.001\n2,0.0025\n",
    );
}

fn harness(answer: Option<&Path>, checker: Arc<dyn PartChecker>) -> Harness<'static, App> {
    let dialog = FakeDialog {
        answer: answer.map(Path::to_path_buf),
    };
    // No run in these tests; the CLI runner starts nothing until Run.
    let mut app = App::new(Box::new(dialog), None, None, Box::new(CliRunner::new(None)));
    app.library_mut().set_checker(checker);
    let mut harness = Harness::builder()
        .with_size(eframe::egui::vec2(1400.0, 1000.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
}

/// Opens the panel and loads `dir` through the folder field.
fn load(harness: &mut Harness<'_, App>, dir: &Path) {
    harness
        .get_by_role_and_label(Role::Button, LIBRARY_BUTTON)
        .click();
    harness.run();
    type_into(harness, FOLDER_LABEL, &dir.display().to_string());
    harness.get_by_role_and_label(Role::Button, "Load").click();
    harness.run();
}

/// Replaces the text of the field `label`.
fn type_into(harness: &mut Harness<'_, App>, label: &str, text: &str) {
    let field = harness.get_by_role_and_label(Role::TextInput, label);
    field.focus();
    field.set_text_value_accesskit(text);
    harness.run();
}

fn open_part(harness: &mut Harness<'_, App>, id: &str) {
    harness.get_by_label(id).click();
    harness.run();
}

/// Runs frames until `label` shows, at most `limit`. Returns the time taken.
fn wait_for(harness: &mut Harness<'_, App>, label: &str, limit: Duration) -> Duration {
    wait_until(harness, &format!("'{label}' shown"), limit, |harness| {
        harness.query_by_label(label).is_some()
    })
}

/// Runs frames until `done` holds, at most `limit`. Returns the time taken.
/// One `harness.run()` stops at the first frame that asks only for a later
/// repaint, e.g. while a check runs; this keeps stepping (studio#027).
fn wait_until(
    harness: &mut Harness<'_, App>,
    what: &str,
    limit: Duration,
    done: impl Fn(&Harness<'_, App>) -> bool,
) -> Duration {
    let start = Instant::now();
    while !done(harness) {
        assert!(start.elapsed() < limit, "not within {limit:?}: {what}");
        std::thread::sleep(Duration::from_millis(10));
        harness.step();
    }
    start.elapsed()
}

#[test]
fn library_panel_search_lists_parts() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    harness.get_by_label(&format!("4 parts in {}", dir.path().display()));
    type_into(&mut harness, SEARCH_LABEL, "generic_r");

    harness.get_by_label("generic_resistor");
    harness.get_by_label("passive/resistor | pins: p, n | CC-BY-4.0");
    harness.get_by_label("generic_rgb_led_addressable");
    harness.get_by_label("load/led | pins: vdd | CC-BY-4.0");
    // Category tree.
    harness.get_by_label("passive");
    harness.get_by_label("resistor");
    assert!(harness.query_by_label("generic_capacitor").is_none());
    assert!(harness.query_by_label("generic_load_custom").is_none());

    type_into(&mut harness, SEARCH_LABEL, "nothing like this");
    harness.get_by_label("No parts match");
}

#[test]
fn library_panel_errors_missing_folder() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, &missing);
    harness.get_by_label(&format!(
        "error STU180: library folder not found: {}",
        missing.display()
    ));
    assert!(harness.state().library().library().is_none());
    assert!(harness.query_by_label("No parts match").is_none());
}

#[test]
fn part_editor_form_has_one_field_per_parameter() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_resistor");

    for name in ["resistance", "tc1", "label"] {
        harness.get_by_role_and_label(Role::TextInput, name);
    }
    harness.get_by_label("Ohm");
    harness.get_by_label("1/K");
    harness.get_by_label("range >= 1 uOhm");
    harness.get_by_label("Resistance at 25 degC");
    // `label` has no unit, no range, no help: only its name and value.
    assert_eq!(
        harness.state().library().part().unwrap().fields()[2].unit,
        None
    );
    wait_for(
        &mut harness,
        "lohuwika-libcheck: no findings",
        Duration::from_secs(5),
    );
}

#[test]
fn part_editor_shows_finding_at_field_within_one_second() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_resistor");
    wait_for(
        &mut harness,
        "lohuwika-libcheck: no findings",
        Duration::from_secs(5),
    );

    let start = Instant::now();
    type_into(&mut harness, "resistance", "-1");
    wait_for(
        &mut harness,
        "E0033: `default` is outside the limits",
        Duration::from_secs(1),
    );
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "{:?}",
        start.elapsed()
    );
    harness.get_by_label("lohuwika-libcheck: 1 findings");
    assert!(harness.query_by_label("Other findings").is_none());
}

#[test]
fn part_editor_errors_without_libcheck() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let missing = dir.path().join("no-such-libcheck");
    let mut harness = harness(None, Arc::new(CliChecker::with_program(missing)));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_resistor");
    wait_for(
        &mut harness,
        "error STU181: lohuwika-libcheck not found; set lohuwika_path in File > Settings",
        Duration::from_secs(5),
    );
    // The form stays usable.
    harness.get_by_role_and_label(Role::TextInput, "resistance");
}

#[test]
fn part_editor_plots_curve_with_units() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_load_custom");
    harness.get_by_label("Curve current_vs_voltage (data/iv.csv)");
    harness.get_by_label("x: voltage [V]");
    harness.get_by_label("y: current [A]");
    assert!(harness.query_by_label("Need at least 2 points").is_none());
    harness.get_by_label("This part has no parameters");
}

#[test]
fn part_editor_curve_errors_one_point() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    write(
        &dir.path().join("loads/data/iv.csv"),
        "voltage,current\nV,A\n1,0.001\n",
    );
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_load_custom");
    harness.get_by_label("Need at least 2 points");
    assert!(harness.query_by_label("x: voltage [V]").is_none());
}

#[test]
fn part_editor_saves_with_backup() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let file = dir.path().join("passive").join("generic_resistor.toml");
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_resistor");
    type_into(&mut harness, "resistance", "4.7 kOhm");
    harness.get_by_role_and_label(Role::Button, "Save").click();
    harness.run();
    wait_for(&mut harness, "Saved", Duration::from_secs(10));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        RESISTOR.replace("default = \"1 kOhm\"", "default = \"4.7 kOhm\"")
    );
    assert_eq!(fs::read_to_string(backup_path(&file)).unwrap(), RESISTOR);
}

/// studio#027: the first check result arrives between the last frame and
/// the Save click. Its status line must not move Save away from the pointer.
#[test]
fn part_editor_save_click_while_check_finishes() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let file = dir.path().join("passive").join("generic_resistor.toml");
    let gate = Arc::new(Gate::default());
    let mut harness = harness(None, Arc::new(GatedChecker(Arc::clone(&gate))));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_resistor");
    type_into(&mut harness, "resistance", "4.7 kOhm");
    assert!(
        harness
            .query_by_label("lohuwika-libcheck: no findings")
            .is_none()
    );
    let save = harness.get_by_role_and_label(Role::Button, "Save");
    gate.open();
    save.click();
    harness.run();
    wait_for(
        &mut harness,
        "lohuwika-libcheck: no findings",
        Duration::from_secs(10),
    );
    assert!(!harness.state().library().part().unwrap().is_modified());
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        RESISTOR.replace("default = \"1 kOhm\"", "default = \"4.7 kOhm\"")
    );
}

/// True when `file` can still be opened for writing, as for root despite
/// the read-only flag. Opens in append mode and writes nothing.
fn file_is_writable(file: &Path) -> bool {
    fs::OpenOptions::new().append(true).open(file).is_ok()
}

#[test]
fn part_editor_save_errors_on_read_only_file() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let file = dir.path().join("passive").join("generic_resistor.toml");
    let mut harness = harness(None, Arc::new(FakeChecker));
    load(&mut harness, dir.path());
    open_part(&mut harness, "generic_resistor");
    type_into(&mut harness, "resistance", "4.7 kOhm");
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions.clone()).unwrap();
    // As root (Docker, many CI runners) a read-only file stays writable;
    // the save error cannot occur there (studio#023, TC-023-2).
    if file_is_writable(&file) {
        println!("skipped: file writable (root?)");
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&file, permissions).unwrap();
        return;
    }

    harness.get_by_role_and_label(Role::Button, "Save").click();
    harness.run();
    let prefix = format!("error STU182: cannot save '{}': ", file.display());
    wait_until(
        &mut harness,
        &format!("'{prefix}' shown"),
        Duration::from_secs(10),
        |harness| harness.query_by_label_contains(&prefix).is_some(),
    );
    harness.get_by_label_contains(&prefix);
    let part = harness.state().library().part().unwrap();
    assert!(part.is_modified());
    assert_eq!(part.fields()[0].value, "4.7 kOhm");
    assert_eq!(fs::read_to_string(&file).unwrap(), RESISTOR);

    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&file, permissions).unwrap();
}

/// Source folder with one new part and one with the id of the resistor.
fn import_source(dir: &Path) -> PathBuf {
    let source = dir.join("incoming");
    write(
        &source.join("generic_resistor.toml"),
        &RESISTOR.replace("Linear resistor", "Other resistor"),
    );
    write(
        &source.join("generic_diode.toml"),
        &CAPACITOR
            .replace("generic_capacitor", "generic_diode")
            .replace("passive/capacitor", "semiconductor/diode"),
    );
    source
}

fn start_import(harness: &mut Harness<'_, App>) {
    harness
        .get_by_role_and_label(Role::Button, "Import parts")
        .click();
    harness.run();
    harness.get_by_label("New parts");
    harness.get_by_label("generic_diode");
    harness.get_by_label("Conflicts (same id)");
    harness.get_by_role_and_label(Role::RadioButton, "Keep");
    harness.get_by_role_and_label(Role::RadioButton, "Replace");
    harness.get_by_role_and_label(Role::RadioButton, "Rename");
}

#[test]
fn import_adds_new_part_and_lists_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib");
    library(&lib);
    let source = import_source(dir.path());
    let mut harness = harness(Some(&source), Arc::new(FakeChecker));
    load(&mut harness, &lib);
    start_import(&mut harness);

    harness
        .get_by_role_and_label(Role::RadioButton, "Rename")
        .click();
    harness.run();
    type_into(
        &mut harness,
        "New id for generic_resistor",
        "generic_resistor_other",
    );
    harness
        .get_by_role_and_label(Role::Button, "Import")
        .click();
    harness.run();
    harness.get_by_label("Import done: 2 added, 0 replaced, 0 kept");
    assert!(lib.join("generic_diode.toml").is_file());
    assert!(
        fs::read_to_string(lib.join("generic_resistor_other.toml"))
            .unwrap()
            .contains("id = \"generic_resistor_other\"")
    );
    assert_eq!(
        fs::read_to_string(lib.join("passive").join("generic_resistor.toml")).unwrap(),
        RESISTOR
    );
    // The panel shows the new parts.
    harness.get_by_label("generic_diode");
    harness.get_by_label("generic_resistor_other");
}

#[test]
fn import_keep_leaves_original_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib");
    library(&lib);
    let source = import_source(dir.path());
    let original = lib.join("passive").join("generic_resistor.toml");
    let before = fs::read(&original).unwrap();
    let mut harness = harness(Some(&source), Arc::new(FakeChecker));
    load(&mut harness, &lib);
    start_import(&mut harness);
    // Keep is the default choice.
    harness
        .get_by_role_and_label(Role::Button, "Import")
        .click();
    harness.run();
    harness.get_by_label("Import done: 1 added, 0 replaced, 1 kept");
    assert_eq!(fs::read(&original).unwrap(), before);
    assert!(!backup_path(&original).exists());
}

#[test]
fn import_errors_invalid_new_id() {
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib");
    library(&lib);
    let source = import_source(dir.path());
    let mut harness = harness(Some(&source), Arc::new(FakeChecker));
    load(&mut harness, &lib);
    start_import(&mut harness);
    harness
        .get_by_role_and_label(Role::RadioButton, "Rename")
        .click();
    harness.run();
    type_into(&mut harness, "New id for generic_resistor", "Bad Id");
    harness
        .get_by_role_and_label(Role::Button, "Import")
        .click();
    harness.run();
    harness.get_by_label(
        "error STU185: invalid part id 'Bad Id': use a lowercase letter, then lowercase letters, digits or '_'",
    );
    assert!(!lib.join("generic_diode.toml").exists());
}

// studio#025: the `lohuwika_path` setting reaches the library panel.

/// Text of the STU181 error, as shown at the editor.
const NO_LIBCHECK: &str =
    "error STU181: lohuwika-libcheck not found; set lohuwika_path in File > Settings";

/// Finding of `fake-libcheck` for `default = -1`.
const FAKE_FINDING: &str = "E0033: `default` (-1) is outside the limits";

/// Resistor with `tc1` default `-1`: `fake-libcheck` gives `E0033`.
fn negative_resistor() -> String {
    RESISTOR.replace("default = 0", "default = -1")
}

/// Eval setup: `LOHUWIKA_BIN` and `PATH` hold no `lohuwika-libcheck` and no
/// LoHuWiKa `library/`. Otherwise the negative checks prove nothing.
fn assert_clean_environment() {
    let env = std::env::var_os(LOHUWIKA_BIN_ENV);
    let path = std::env::var_os("PATH");
    assert!(
        find_libcheck(None, env.as_deref(), path.as_deref()).is_err(),
        "setup: LOHUWIKA_BIN or PATH has a lohuwika-libcheck"
    );
    assert!(
        find_installed_library(None, env.as_deref(), path.as_deref()).is_none(),
        "setup: LOHUWIKA_BIN or PATH has a LoHuWiKa library/"
    );
}

/// `fake-libcheck`: test bin of studio-core. A bin of another package has
/// no `CARGO_BIN_EXE_*`; `cargo test --workspace` builds it into
/// `target/<profile>/`. The test binary sits below that folder: in `deps/`
/// (old layout) or deeper in `build/<package>/<hash>/...` (Rust 1.100 on
/// CI). So search the folders above the test binary, then
/// `CARGO_TARGET_DIR` and the workspace `target/`.
fn fake_libcheck() -> PathBuf {
    let name = format!("fake-libcheck{}", std::env::consts::EXE_SUFFIX);
    let exe = std::env::current_exe().unwrap_or_default();
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let targets = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .into_iter()
        .chain([workspace])
        .map(|dir| dir.join(profile));
    let candidates: Vec<PathBuf> = exe
        .ancestors()
        .skip(1)
        .map(Path::to_path_buf)
        .chain(targets)
        .map(|dir| dir.join(&name))
        .collect();
    let found = candidates.iter().find(|file| file.is_file());
    assert!(
        found.is_some(),
        "setup: {name} not found in {candidates:?}; run `cargo test --workspace`"
    );
    found.cloned().unwrap_or_default()
}

/// [`fake_libcheck`] copied as `lohuwika-libcheck` into `bin`.
fn install_fake_libcheck(bin: &Path) {
    let fake = fake_libcheck();
    let suffix = std::env::consts::EXE_SUFFIX;
    let copy = fs::create_dir_all(bin)
        .and_then(|()| fs::copy(&fake, bin.join(format!("{LIBCHECK_PROGRAM}{suffix}"))));
    if let Err(error) = copy {
        unreachable!("cannot copy '{}': {error}", fake.display());
    }
}

/// App with `settings_file`, the real `CliChecker` of the app (no fake set).
fn settings_harness(settings_file: Option<PathBuf>) -> Harness<'static, App> {
    let dialog = FakeDialog { answer: None };
    let app = App::new(
        Box::new(dialog),
        None,
        settings_file,
        Box::new(CliRunner::new(None)),
    );
    let mut harness = Harness::builder()
        .with_size(eframe::egui::vec2(1400.0, 1000.0))
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
}

fn save_setting(file: &Path, lohuwika_path: &Path) {
    let saved = Settings {
        lohuwika_path: Some(lohuwika_path.to_path_buf()),
    }
    .save(file);
    if let Err(error) = saved {
        unreachable!("cannot save '{}': {error}", file.display());
    }
}

/// Library with the resistor at `default = -1`; returns the part file.
fn negative_library(dir: &Path) -> PathBuf {
    library(dir);
    let file = dir.join("passive").join("generic_resistor.toml");
    write(&file, &negative_resistor());
    file
}

/// Types `text` into the engine field of File > Settings and clicks Save.
fn save_in_settings_dialog(harness: &mut Harness<'_, App>, text: &str) {
    harness.get_by_label("File").click();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Settings")
        .click();
    harness.run();
    let field = harness.get_by_role_and_label(Role::TextInput, ENGINE_LABEL);
    field.focus();
    field.type_text(text);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Save").click();
    harness.run();
}

/// Text of the library folder field.
fn folder_field(harness: &mut Harness<'_, App>) -> String {
    harness
        .get_by_role_and_label(Role::Button, LIBRARY_BUTTON)
        .click();
    harness.run();
    harness
        .get_by_role_and_label(Role::TextInput, FOLDER_LABEL)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

/// C1: saved `lohuwika_path` (folder) finds `lohuwika-libcheck` at start.
#[test]
fn library_checker_uses_saved_lohuwika_path() {
    assert_clean_environment();
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("lohuwika").join("bin");
    install_fake_libcheck(&bin);
    let settings = dir.path().join("studio-settings.toml");
    save_setting(&settings, &bin);
    let lib = dir.path().join("lib");
    negative_library(&lib);

    let mut harness = settings_harness(Some(settings));
    load(&mut harness, &lib);
    open_part(&mut harness, "generic_resistor");
    wait_for(&mut harness, FAKE_FINDING, Duration::from_secs(10));
    harness.get_by_label("lohuwika-libcheck: 1 findings");
    assert!(harness.query_by_label(NO_LIBCHECK).is_none());
}

/// C2: without `lohuwika_path` and nothing in `LOHUWIKA_BIN`/`PATH`: STU181,
/// part file unchanged.
#[test]
fn library_checker_without_lohuwika_path_errors() {
    assert_clean_environment();
    let dir = tempfile::tempdir().unwrap();
    let lib = dir.path().join("lib");
    let file = negative_library(&lib);

    let mut harness = settings_harness(None);
    load(&mut harness, &lib);
    open_part(&mut harness, "generic_resistor");
    wait_for(&mut harness, NO_LIBCHECK, Duration::from_secs(10));
    assert!(harness.query_by_label(FAKE_FINDING).is_none());
    assert_eq!(fs::read_to_string(&file).unwrap(), negative_resistor());
}

/// C3: `lohuwika_path` saved in File > Settings counts for the next part.
#[test]
fn library_checker_follows_settings_save() {
    assert_clean_environment();
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("lohuwika").join("bin");
    install_fake_libcheck(&bin);
    let settings = dir.path().join("config").join("studio-settings.toml");
    let lib = dir.path().join("lib");
    negative_library(&lib);

    let mut harness = settings_harness(Some(settings.clone()));
    save_in_settings_dialog(&mut harness, &bin.display().to_string());
    assert_eq!(Settings::load(&settings).lohuwika_path, Some(bin));
    assert!(
        harness.query_by_label(ENGINE_LABEL).is_none(),
        "dialog closed"
    );
    load(&mut harness, &lib);
    open_part(&mut harness, "generic_resistor");
    wait_for(&mut harness, FAKE_FINDING, Duration::from_secs(10));
    assert!(harness.query_by_label(NO_LIBCHECK).is_none());
}

/// C4: Save fails (`STU014`): the checker stays as before.
#[test]
fn library_checker_unchanged_when_settings_save_fails() {
    assert_clean_environment();
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("lohuwika").join("bin");
    install_fake_libcheck(&bin);
    // A file where the settings folder should be: no write, also as root.
    let blocker = dir.path().join("blocker");
    write(&blocker, "not a folder");
    let settings = blocker.join("studio-settings.toml");
    let lib = dir.path().join("lib");
    negative_library(&lib);

    let mut harness = settings_harness(Some(settings.clone()));
    save_in_settings_dialog(&mut harness, &bin.display().to_string());
    harness.get_by_label_contains("error STU014: ");
    assert_eq!(harness.state().settings().lohuwika_path, None);
    assert!(!settings.exists());
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    harness.run();
    load(&mut harness, &lib);
    open_part(&mut harness, "generic_resistor");
    wait_for(&mut harness, NO_LIBCHECK, Duration::from_secs(10));
    assert!(harness.query_by_label(FAKE_FINDING).is_none());
}

/// C5: folder field starts at `library/` next to the saved `lohuwika_path`.
#[test]
fn library_folder_starts_next_to_lohuwika_path() {
    assert_clean_environment();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("lohuwika");
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    write(
        &root.join("library").join(LIBRARY_MANIFEST),
        "format_version = \"0.1\"\n",
    );
    let settings = dir.path().join("studio-settings.toml");
    save_setting(&settings, &bin);

    let mut harness = settings_harness(Some(settings));
    assert_eq!(
        folder_field(&mut harness),
        root.join("library").display().to_string()
    );
}

/// C6: no `library/` near the saved `lohuwika_path`: folder field empty.
#[test]
fn library_folder_empty_without_library_near_lohuwika_path() {
    assert_clean_environment();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("lohuwika");
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    // `library/` without manifest does not count.
    fs::create_dir_all(root.join("library")).unwrap();
    let settings = dir.path().join("studio-settings.toml");
    save_setting(&settings, &bin);

    let mut harness = settings_harness(Some(settings));
    assert_eq!(folder_field(&mut harness), "");
}
