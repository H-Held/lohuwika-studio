// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Library browser and part editor (studio#018), without GUI.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use studio_core::{
    CHECK_DELAY, CheckJob, CliChecker, CurvePreview, Diagnostic, Error, LiveCheck, NEED_POINTS,
    ParamKind, PartChecker, PartDoc, Resolution, apply_import, backup_path, category_tree,
    curve_preview, find_installed_library, find_libcheck, parse_libcheck_json, part_matches,
    place_diagnostics, plan_import, scan_library,
};

const RESISTOR: &str = r#"# SPDX-License-Identifier: CC-BY-4.0
format_version = "0.1"

[part]
id = "generic_resistor"
name = "Resistor"
version = "0.1.0"
category = "passive/resistor"
description = "Linear resistor"
author = "The LoHuWiKa Authors"
license = "CC-BY-4.0"
quality = "draft"

[part.source]
kind = "textbook"
title = "Ohm's law"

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
default = "1 kOhm" # nominal
min = "1 uOhm"
description = "Resistance at 25 degC"

[[parameters]]
name = "tc1"
type = "real"
unit = "1/K"
default = 0
max = 0.01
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

[[pins]]
name = "n"
role = "analog"
"#;

const RGB_LED: &str = r#"format_version = "0.1"

[part]
id = "generic_rgb_led_addressable"
name = "Addressable RGB LED"
category = "load/led"
description = "Serial RGB LED"
compatible = ["WS2812B", "SK6812"]
license = "CC-BY-4.0"

[[pins]]
name = "vdd"
role = "power"

[[pins]]
name = "din"
role = "input"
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

const IV_CSV: &str = "# example\nvoltage,current\nV,A\n0,0\n1,0.001\n2,0.0025\n";

const MANIFEST: &str = r#"format_version = "0.1"

[library]
name = "test"
parts = ["parts/*.toml", "parts/loads/*.toml"]
"#;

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

/// Library with a manifest: resistor, capacitor, RGB LED, load with curve,
/// and an invalid test part outside the manifest patterns.
fn library(dir: &Path) {
    write(&dir.join("library.toml"), MANIFEST);
    write(&dir.join("parts/generic_resistor.toml"), RESISTOR);
    write(&dir.join("parts/generic_capacitor.toml"), CAPACITOR);
    write(
        &dir.join("parts/loads/generic_rgb_led_addressable.toml"),
        RGB_LED,
    );
    write(&dir.join("parts/loads/generic_load_custom.toml"), LOAD);
    write(&dir.join("parts/loads/data/iv.csv"), IV_CSV);
    write(
        &dir.join("tests/invalid/bad.toml"),
        "[part]\nid = \"bad\"\n",
    );
}

fn ids(parts: &[studio_core::PartInfo]) -> Vec<&str> {
    parts.iter().map(|part| part.id.as_str()).collect()
}

fn fake_libcheck() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fake-libcheck"))
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

#[test]
fn scan_lists_manifest_parts_sorted_by_category() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let library = scan_library(dir.path()).unwrap();
    assert_eq!(
        ids(&library.parts),
        [
            "generic_rgb_led_addressable",
            "generic_load_custom",
            "generic_capacitor",
            "generic_resistor"
        ]
    );
    let resistor = &library.parts[3];
    assert_eq!(resistor.category, "passive/resistor");
    assert_eq!(resistor.pins, ["p", "n"]);
    assert_eq!(resistor.license, "CC-BY-4.0");
    assert_eq!(resistor.name, "Resistor");
    assert_eq!(
        resistor.file,
        dir.path().join("parts").join("generic_resistor.toml")
    );
    assert!(library.unreadable.is_empty());
}

#[test]
fn scan_without_manifest_takes_every_part_file() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("a/r.toml"), RESISTOR);
    write(&dir.path().join("c.toml"), CAPACITOR);
    write(&dir.path().join("notes.toml"), "title = \"not a part\"\n");
    let library = scan_library(dir.path()).unwrap();
    assert_eq!(
        ids(&library.parts),
        ["generic_capacitor", "generic_resistor"]
    );
    assert!(library.unreadable.is_empty());
}

#[test]
fn scan_errors_missing_folder() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope");
    let error = scan_library(&missing).unwrap_err();
    assert_eq!(error.code(), "STU180");
    assert_eq!(
        error.to_string(),
        format!("library folder not found: {}", missing.display())
    );
}

#[test]
fn scan_errors_listed_broken_file() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    write(&dir.path().join("parts/broken.toml"), "id = = 1\n");
    write(&dir.path().join("parts/nopart.toml"), "a = 1\n");
    let library = scan_library(dir.path()).unwrap();
    assert_eq!(library.parts.len(), 4);
    let names: Vec<_> = library
        .unreadable
        .iter()
        .map(|(file, _)| file.file_name().unwrap().to_str().unwrap())
        .collect();
    assert_eq!(names, ["broken.toml", "nopart.toml"]);
    assert_eq!(library.unreadable[1].1, "no [part] table with an id");
}

#[test]
fn search_by_id_compatible_and_description() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let parts = scan_library(dir.path()).unwrap().parts;
    let found = |query: &str| -> Vec<&str> {
        parts
            .iter()
            .filter(|part| part_matches(part, query))
            .map(|part| part.id.as_str())
            .collect()
    };
    assert_eq!(
        found("generic_r"),
        ["generic_rgb_led_addressable", "generic_resistor"]
    );
    assert_eq!(found("ws2812"), ["generic_rgb_led_addressable"]);
    assert_eq!(found("IDEAL"), ["generic_capacitor"]);
    assert_eq!(found("  ").len(), 4);
    assert_eq!(found("serial rgb"), ["generic_rgb_led_addressable"]);
    // Name and category are not searched.
    assert!(found("Addressable RGB").is_empty());
    assert!(found("passive").is_empty());
    assert!(found("nothing like this").is_empty());
}

#[test]
fn category_tree_nests_by_slash() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let parts = scan_library(dir.path()).unwrap().parts;
    let all: Vec<usize> = (0..parts.len()).collect();
    let tree = category_tree(&parts, &all);
    let names: Vec<_> = tree.iter().map(|node| node.name.as_str()).collect();
    assert_eq!(names, ["load", "passive"]);
    let passive: Vec<_> = tree[1].children.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(passive, ["capacitor", "resistor"]);
    assert_eq!(tree[1].children[1].parts, [3]);
    assert!(tree[1].parts.is_empty());
    // Only the shown parts.
    let tree = category_tree(&parts, &[3]);
    assert_eq!(tree.len(), 1);
    assert_eq!(tree[0].children.len(), 1);
}

#[test]
fn find_libcheck_next_to_setting_env_or_in_path() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    let other = dir.path().join("other");
    write(&bin.join(exe("lohuwika-libcheck")), "");
    write(&other.join(exe("lohuwika-libcheck")), "");
    let expected = bin.join(exe("lohuwika-libcheck"));
    // Setting: the lohuwika program or its folder.
    let program = bin.join(exe("lohuwika"));
    assert_eq!(find_libcheck(Some(&program), None, None).unwrap(), expected);
    assert_eq!(find_libcheck(Some(&bin), None, None).unwrap(), expected);
    // The setting wins over LOHUWIKA_BIN and PATH.
    assert_eq!(
        find_libcheck(Some(&bin), Some(other.as_os_str()), None).unwrap(),
        expected
    );
    assert_eq!(
        find_libcheck(None, Some(program.as_os_str()), None).unwrap(),
        expected
    );
    let path_var = std::env::join_paths([dir.path().join("empty"), bin.clone()]).unwrap();
    assert_eq!(
        find_libcheck(None, Some(OsStr::new("")), Some(&path_var)).unwrap(),
        expected
    );
}

#[test]
fn find_libcheck_errors_when_missing() {
    let dir = tempfile::tempdir().unwrap();
    let path_var = std::env::join_paths([dir.path()]).unwrap();
    let error = find_libcheck(Some(dir.path()), None, Some(&path_var)).unwrap_err();
    assert_eq!(error, Error::LibcheckNotFound);
    assert_eq!(error.code(), "STU181");
    assert_eq!(
        error.to_string(),
        "lohuwika-libcheck not found; set lohuwika_path in File > Settings"
    );
}

#[test]
fn installed_library_of_checkout_and_archive() {
    let dir = tempfile::tempdir().unwrap();
    // Source checkout: target/release/lohuwika, library/ two levels up.
    let checkout = dir.path().join("LoHuWiKa");
    write(&checkout.join("library/library.toml"), MANIFEST);
    let release = checkout.join("target/release");
    write(&release.join(exe("lohuwika")), "");
    let path_var = std::env::join_paths([release.clone()]).unwrap();
    assert_eq!(
        find_installed_library(None, None, Some(&path_var)),
        Some(checkout.join("library"))
    );
    // Release archive: library/ next to the program.
    let archive = dir.path().join("lohuwika-0.1.0");
    write(&archive.join("library/library.toml"), MANIFEST);
    let program = archive.join(exe("lohuwika"));
    assert_eq!(
        find_installed_library(Some(&program), None, Some(&path_var)),
        Some(archive.join("library"))
    );
}

#[test]
fn installed_library_none_without_programs() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("library/library.toml"), MANIFEST);
    // A PATH folder without lohuwika programs does not count.
    let path_var = std::env::join_paths([dir.path()]).unwrap();
    assert_eq!(find_installed_library(None, None, Some(&path_var)), None);
    assert_eq!(find_installed_library(None, None, None), None);
}

/// Report of the real `lohuwika-libcheck` 0.1.0 for a resistor with
/// `default = -1`.
const REAL_REPORT: &str = r#"{
  "schema": "lohuwika-libcheck-diagnostics/1",
  "diagnostics": [
    {"code": "E0033", "severity": "error", "message": "`default` (-1) of parameter `resistance` is outside [1e-06, inf]", "file": "/x/r.toml", "line": 34, "column": 11, "length": 2, "hint": "change the default or the limits", "explain": "lohuwika-libcheck explain E0033"}
  ],
  "summary": {"files": 1, "errors": 1, "warnings": 0}
}
"#;

#[test]
fn libcheck_report_is_read() {
    let list = parse_libcheck_json(REAL_REPORT).unwrap();
    assert_eq!(
        list,
        [Diagnostic {
            code: "E0033".to_string(),
            severity: "error".to_string(),
            message: "`default` (-1) of parameter `resistance` is outside [1e-06, inf]".to_string(),
            line: 34,
            hint: "change the default or the limits".to_string(),
        }]
    );
    assert!(list[0].is_error());
    assert_eq!(
        list[0].text(),
        "E0033: `default` (-1) of parameter `resistance` is outside [1e-06, inf]"
    );
    let empty = r#"{"schema": "lohuwika-libcheck-diagnostics/1", "diagnostics": []}"#;
    assert!(parse_libcheck_json(empty).unwrap().is_empty());
}

#[test]
fn libcheck_report_errors() {
    let error = parse_libcheck_json(r#"{"schema": "other/2", "diagnostics": []}"#).unwrap_err();
    assert_eq!(error.code(), "STU183");
    assert_eq!(
        error.to_string(),
        "lohuwika-libcheck failed: unknown report schema 'other/2', expected 'lohuwika-libcheck-diagnostics/1'"
    );
    let error =
        parse_libcheck_json(r#"{"schema": "lohuwika-libcheck-diagnostics/1"}"#).unwrap_err();
    assert_eq!(
        error.to_string(),
        "lohuwika-libcheck failed: unreadable report: no diagnostics list"
    );
    let error = parse_libcheck_json("nope").unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("lohuwika-libcheck failed: unreadable report: "),
        "{error}"
    );
}

#[test]
fn cli_checker_runs_program_and_reads_report() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("r.toml");
    write(&file, &RESISTOR.replace("\"1 kOhm\" # nominal", "-1"));
    let list = CliChecker::with_program(fake_libcheck())
        .check(&file)
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].code, "E0033");
    assert_eq!(list[0].line, 30);
    // No findings: exit 0, empty list.
    write(&file, RESISTOR);
    assert!(
        CliChecker::with_program(fake_libcheck())
            .check(&file)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn cli_checker_errors_on_failure_and_missing_program() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("r.toml");
    write(&file, "# fake: exit 3 boom\n");
    let error = CliChecker::with_program(fake_libcheck())
        .check(&file)
        .unwrap_err();
    assert_eq!(error.code(), "STU183");
    assert_eq!(
        error.to_string(),
        "lohuwika-libcheck failed: exit code 3: boom"
    );

    write(&file, "# fake: garbage\n");
    let error = CliChecker::with_program(fake_libcheck())
        .check(&file)
        .unwrap_err();
    assert_eq!(error.code(), "STU183");

    let missing = dir.path().join(exe("lohuwika-libcheck"));
    let error = CliChecker::with_program(missing).check(&file).unwrap_err();
    assert_eq!(error, Error::LibcheckNotFound);
}

#[test]
fn part_form_fields_from_parameters() {
    let doc = PartDoc::parse(Path::new("r.toml"), RESISTOR).unwrap();
    assert_eq!(doc.id(), "generic_resistor");
    assert_eq!(doc.header("category"), "passive/resistor");
    let fields = doc.fields();
    let names: Vec<_> = fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["resistance", "tc1", "label"]);
    assert_eq!(fields[0].kind, ParamKind::Real);
    assert_eq!(fields[0].unit.as_deref(), Some("Ohm"));
    assert_eq!(fields[0].value, "1 kOhm");
    assert_eq!(fields[0].help.as_deref(), Some("Resistance at 25 degC"));
    assert_eq!(fields[0].range_text().as_deref(), Some(">= 1 uOhm"));
    assert_eq!(fields[1].value, "0");
    assert_eq!(fields[1].range_text().as_deref(), Some("<= 0.01"));
    // A field without unit and limits.
    assert_eq!(fields[2].kind, ParamKind::Text);
    assert_eq!(fields[2].unit, None);
    assert_eq!(fields[2].range_text(), None);
    assert_eq!(fields[2].help, None);
    assert!(!doc.is_modified());
}

#[test]
fn part_errors_when_not_a_part() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("x.toml");
    write(&file, "a = 1\n");
    let error = PartDoc::open(&file).unwrap_err();
    assert_eq!(error.code(), "STU184");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot read part '{}': no [part] table with an id",
            file.display()
        )
    );
    let missing = dir.path().join("missing.toml");
    assert_eq!(PartDoc::open(&missing).unwrap_err().code(), "STU184");
}

#[test]
fn set_value_changes_only_the_value() {
    let mut doc = PartDoc::parse(Path::new("r.toml"), RESISTOR).unwrap();
    doc.set_value(0, "-1");
    assert_eq!(
        doc.text(),
        RESISTOR.replace("default = \"1 kOhm\" # nominal", "default = -1 # nominal")
    );
    assert!(doc.is_modified());
    assert_eq!(doc.fields()[0].value, "-1");
    // Quantities are strings, numbers stay as written.
    doc.set_value(0, "4.7 kOhm");
    doc.set_value(1, "1e-3");
    doc.set_value(2, "5");
    let text = doc.text();
    assert!(
        text.contains("default = \"4.7 kOhm\" # nominal\n"),
        "{text}"
    );
    assert!(text.contains("default = 1e-3\n"), "{text}");
    assert!(text.contains("default = \"5\"\n"), "{text}");
    // Unknown field: nothing changes.
    doc.set_value(9, "x");
    assert_eq!(doc.text(), text);
}

#[test]
fn field_lines_cover_each_parameter_table() {
    let doc = PartDoc::parse(Path::new("r.toml"), RESISTOR).unwrap();
    // [[parameters]] headers at lines 26, 34 and 42; [model] at 47.
    assert_eq!(doc.field_lines(), [26..34, 34..42, 42..47]);
}

#[test]
fn diagnostics_placed_at_fields_or_other() {
    let diagnostic = |line: u32| Diagnostic {
        code: "E0001".to_string(),
        severity: "error".to_string(),
        message: String::new(),
        line,
        hint: String::new(),
    };
    let report = place_diagnostics(
        vec![
            diagnostic(28),
            diagnostic(0),
            diagnostic(33),
            diagnostic(50),
        ],
        &[24..32, 32..40],
    );
    assert_eq!(report.fields[0], [diagnostic(28)]);
    assert_eq!(report.fields[1], [diagnostic(33)]);
    assert_eq!(report.other, [diagnostic(0), diagnostic(50)]);
}

#[test]
fn save_writes_file_and_backup() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("generic_resistor.toml");
    write(&file, RESISTOR);
    let mut doc = PartDoc::open(&file).unwrap();
    doc.set_value(1, "0.002");
    doc.save().unwrap();
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        RESISTOR.replace("default = 0\n", "default = 0.002\n")
    );
    assert_eq!(fs::read_to_string(backup_path(&file)).unwrap(), RESISTOR);
    assert_eq!(
        backup_path(&file),
        dir.path().join("generic_resistor.toml.bak")
    );
    assert!(!doc.is_modified());
}

/// True when `file` can still be opened for writing, as for root despite
/// the read-only flag. Opens in append mode and writes nothing.
fn file_is_writable(file: &Path) -> bool {
    fs::OpenOptions::new().append(true).open(file).is_ok()
}

#[test]
fn save_errors_on_read_only_file_and_keeps_changes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("generic_resistor.toml");
    write(&file, RESISTOR);
    let mut doc = PartDoc::open(&file).unwrap();
    doc.set_value(1, "0.002");
    let mut permissions = fs::metadata(&file).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&file, permissions.clone()).unwrap();
    // As root (Docker, many CI runners) a read-only file stays writable;
    // the save error cannot occur there (studio#023, TC-023-1).
    if file_is_writable(&file) {
        println!("skipped: file writable (root?)");
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&file, permissions).unwrap();
        return;
    }

    let error = doc.save().unwrap_err();
    assert_eq!(error.code(), "STU182");
    let text = error.to_string();
    let prefix = format!("cannot save '{}': ", file.display());
    assert!(text.starts_with(&prefix), "{text}");
    assert!(text.len() > prefix.len(), "{text}");
    assert!(doc.is_modified());
    assert_eq!(doc.fields()[1].value, "0.002");
    assert_eq!(fs::read_to_string(&file).unwrap(), RESISTOR);
    assert!(!backup_path(&file).exists());

    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    fs::set_permissions(&file, permissions).unwrap();
}

/// Checker that counts calls and gives E0033 for a negative default.
#[derive(Default)]
struct CountingChecker {
    calls: AtomicUsize,
    texts: Mutex<Vec<String>>,
}

impl PartChecker for CountingChecker {
    fn check(&self, file: &Path) -> Result<Vec<Diagnostic>, Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let text = fs::read_to_string(file).map_err(|error| Error::LibcheckFailed {
            reason: error.to_string(),
        })?;
        if let Ok(mut texts) = self.texts.lock() {
            texts.push(text.clone());
        }
        Ok(text
            .lines()
            .enumerate()
            .filter(|(_, line)| line.starts_with("default = -"))
            .map(|(index, _)| Diagnostic {
                code: "E0033".to_string(),
                severity: "error".to_string(),
                message: "negative".to_string(),
                line: u32::try_from(index + 1).unwrap_or(u32::MAX),
                hint: String::new(),
            })
            .collect())
    }
}

#[test]
fn live_check_waits_for_quiet_time() {
    let checker = Arc::new(CountingChecker::default());
    let mut live = LiveCheck::new(checker.clone());
    let mut doc = PartDoc::parse(Path::new("r.toml"), RESISTOR).unwrap();
    let start = Instant::now();
    doc.set_value(0, "-");
    live.changed(start);
    doc.set_value(0, "-1");
    live.changed(start + Duration::from_millis(100));
    // 299 ms after the last change: no check yet.
    live.poll(start + Duration::from_millis(399), || CheckJob::of(&doc));
    assert_eq!(checker.calls.load(Ordering::SeqCst), 0);
    assert!(live.is_busy());
    assert!(live.result().is_none());
    // 300 ms after the last change: one check of the last text.
    live.poll(start + Duration::from_millis(100) + CHECK_DELAY, || {
        CheckJob::of(&doc)
    });
    live.wait(Duration::from_secs(5), || CheckJob::of(&doc));
    assert_eq!(checker.calls.load(Ordering::SeqCst), 1);
    assert_eq!(checker.texts.lock().unwrap()[0], doc.text());
    let report = live.result().unwrap().as_ref().unwrap();
    assert_eq!(report.fields[0].len(), 1);
    assert_eq!(report.fields[0][0].code, "E0033");
    assert!(report.fields[1].is_empty());
    assert!(report.other.is_empty());
}

#[test]
fn live_check_with_libcheck_process_within_one_second() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let file = dir.path().join("parts/generic_resistor.toml");
    let mut doc = PartDoc::open(&file).unwrap();
    let mut live = LiveCheck::new(Arc::new(CliChecker::with_program(fake_libcheck())));
    let changed = Instant::now();
    doc.set_value(0, "-1");
    live.changed(changed);
    live.wait(Duration::from_secs(5), || CheckJob::of(&doc));
    assert!(
        changed.elapsed() < Duration::from_secs(1),
        "{:?}",
        changed.elapsed()
    );
    let report = live.result().unwrap().as_ref().unwrap();
    assert_eq!(report.fields[0][0].code, "E0033");
    // The original file is not touched by the check.
    assert_eq!(fs::read_to_string(&file).unwrap(), RESISTOR);
}

#[test]
fn live_check_errors_reach_result() {
    let mut doc = PartDoc::parse(Path::new("r.toml"), RESISTOR).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join(exe("lohuwika-libcheck"));
    let mut live = LiveCheck::new(Arc::new(CliChecker::with_program(missing)));
    doc.set_value(0, "1");
    live.check_now(Instant::now());
    live.wait(Duration::from_secs(5), || CheckJob::of(&doc));
    assert_eq!(live.result(), Some(&Err(Error::LibcheckNotFound)));
}

#[test]
fn live_check_other_findings_below_form() {
    let text = format!("{RESISTOR}# fake: other\n");
    let doc = PartDoc::parse(Path::new("r.toml"), &text).unwrap();
    let mut live = LiveCheck::new(Arc::new(CliChecker::with_program(fake_libcheck())));
    live.check_now(Instant::now());
    live.wait(Duration::from_secs(5), || CheckJob::of(&doc));
    let report = live.result().unwrap().as_ref().unwrap();
    assert!(report.fields.iter().all(Vec::is_empty));
    assert_eq!(report.other.len(), 1);
    assert_eq!(report.other[0].text(), "W0110: part has no tests");
}

#[test]
fn curve_preview_reads_csv_columns() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let doc = PartDoc::open(&dir.path().join("parts/loads/generic_load_custom.toml")).unwrap();
    let curve = &doc.curves()[0];
    assert_eq!(curve.x_title(), "voltage [V]");
    assert_eq!(curve.y_title(), "current [A]");
    assert_eq!(
        curve_preview(&dir.path().join("parts/loads"), curve),
        CurvePreview::Plot(vec![[0.0, 0.0], [1.0, 0.001], [2.0, 0.0025]])
    );
}

#[test]
fn curve_preview_needs_two_points() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let data = dir.path().join("parts/loads/data/iv.csv");
    write(&data, "voltage,current\nV,A\n1,0.001\n");
    let doc = PartDoc::open(&dir.path().join("parts/loads/generic_load_custom.toml")).unwrap();
    let preview = curve_preview(&dir.path().join("parts/loads"), &doc.curves()[0]);
    assert_eq!(preview, CurvePreview::TooFewPoints);
    assert_eq!(NEED_POINTS, "Need at least 2 points");
}

#[test]
fn curve_preview_errors() {
    let dir = tempfile::tempdir().unwrap();
    library(dir.path());
    let data = dir.path().join("parts/loads/data/iv.csv");
    let doc = PartDoc::open(&dir.path().join("parts/loads/generic_load_custom.toml")).unwrap();
    let preview = || curve_preview(&dir.path().join("parts/loads"), &doc.curves()[0]);
    let error = |reason: &str| {
        CurvePreview::Error(Error::CannotReadCurve {
            path: dir.path().join("parts/loads").join("data/iv.csv"),
            reason: reason.to_string(),
        })
    };
    write(&data, "volt,current\n0,0\n1,1\n");
    assert_eq!(preview(), error("column 'voltage' missing"));
    write(&data, "voltage,current\n0,0\n1,x\n");
    assert_eq!(preview(), error("line 3: not a number"));
    if let CurvePreview::Error(e) = preview() {
        assert_eq!(e.code(), "STU188");
        assert!(e.to_string().starts_with("cannot read curve '"), "{e}");
    }
    fs::remove_file(&data).unwrap();
    assert!(matches!(
        preview(),
        CurvePreview::Error(Error::CannotReadCurve { .. })
    ));
}

/// Target library with resistor; source folder with a new part (load with
/// curve data) and a different resistor.
fn import_setup(dir: &Path) -> (PathBuf, PathBuf) {
    let target = dir.join("target");
    let source = dir.join("source");
    write(&target.join("parts/generic_resistor.toml"), RESISTOR);
    write(
        &source.join("parts/generic_resistor.toml"),
        &RESISTOR.replace("Linear resistor", "Other resistor"),
    );
    write(&source.join("parts/generic_load_custom.toml"), LOAD);
    write(&source.join("parts/data/iv.csv"), IV_CSV);
    (target, source)
}

#[test]
fn import_lists_new_parts_and_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let (target, source) = import_setup(dir.path());
    let plan = plan_import(&target, &source).unwrap();
    assert_eq!(ids(&plan.new_parts), ["generic_load_custom"]);
    assert_eq!(plan.conflicts.len(), 1);
    assert_eq!(plan.conflicts[0].incoming.id, "generic_resistor");
    assert_eq!(
        plan.conflicts[0].existing.file,
        target.join("parts/generic_resistor.toml")
    );
    assert!(!plan.conflicts[0].identical);
}

#[test]
fn import_keep_leaves_target_part_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let (target, source) = import_setup(dir.path());
    let resistor = target.join("parts/generic_resistor.toml");
    let before = fs::read(&resistor).unwrap();
    let plan = plan_import(&target, &source).unwrap();
    let report = apply_import(&plan, &[Resolution::Keep]).unwrap();
    assert_eq!(fs::read(&resistor).unwrap(), before);
    assert!(!backup_path(&resistor).exists());
    assert_eq!(report.kept, ["generic_resistor"]);
    // The new part and its data file are added.
    let added = target.join("parts/generic_load_custom.toml");
    assert_eq!(report.added, std::slice::from_ref(&added));
    assert_eq!(fs::read_to_string(&added).unwrap(), LOAD);
    assert_eq!(
        fs::read_to_string(target.join("parts/data/iv.csv")).unwrap(),
        IV_CSV
    );
    let ids_after = ids(&scan_library(&target).unwrap().parts)
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    assert_eq!(ids_after, ["generic_load_custom", "generic_resistor"]);
}

#[test]
fn import_replace_keeps_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (target, source) = import_setup(dir.path());
    let resistor = target.join("parts/generic_resistor.toml");
    let plan = plan_import(&target, &source).unwrap();
    let report = apply_import(&plan, &[Resolution::Replace]).unwrap();
    assert_eq!(report.replaced, std::slice::from_ref(&resistor));
    assert_eq!(
        fs::read_to_string(&resistor).unwrap(),
        RESISTOR.replace("Linear resistor", "Other resistor")
    );
    assert_eq!(
        fs::read_to_string(backup_path(&resistor)).unwrap(),
        RESISTOR
    );
}

#[test]
fn import_rename_writes_new_id() {
    let dir = tempfile::tempdir().unwrap();
    let (target, source) = import_setup(dir.path());
    let plan = plan_import(&target, &source).unwrap();
    let report = apply_import(
        &plan,
        &[Resolution::Rename("generic_resistor_b".to_string())],
    )
    .unwrap();
    let renamed = target.join("parts/generic_resistor_b.toml");
    assert!(report.added.contains(&renamed));
    assert_eq!(
        fs::read_to_string(&renamed).unwrap(),
        RESISTOR
            .replace("Linear resistor", "Other resistor")
            .replace("id = \"generic_resistor\"", "id = \"generic_resistor_b\"")
    );
    assert_eq!(
        fs::read_to_string(target.join("parts/generic_resistor.toml")).unwrap(),
        RESISTOR
    );
}

#[test]
fn import_rename_errors_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (target, source) = import_setup(dir.path());
    let plan = plan_import(&target, &source).unwrap();
    let before = fs::read_dir(target.join("parts")).unwrap().count();

    let error = apply_import(&plan, &[Resolution::Rename("Bad-Id".to_string())]).unwrap_err();
    assert_eq!(error.code(), "STU185");
    assert_eq!(
        error.to_string(),
        "invalid part id 'Bad-Id': use a lowercase letter, then lowercase letters, digits or '_'"
    );
    let error = apply_import(
        &plan,
        &[Resolution::Rename("generic_load_custom".to_string())],
    )
    .unwrap_err();
    assert_eq!(error.code(), "STU186");
    assert_eq!(
        error.to_string(),
        "part id 'generic_load_custom' is already in the library"
    );
    assert_eq!(fs::read_dir(target.join("parts")).unwrap().count(), before);
}

#[test]
fn import_errors_missing_folders() {
    let dir = tempfile::tempdir().unwrap();
    let (target, _) = import_setup(dir.path());
    let missing = dir.path().join("missing");
    let error = plan_import(&target, &missing).unwrap_err();
    assert_eq!(error.code(), "STU180");
    assert_eq!(
        error.to_string(),
        format!("library folder not found: {}", missing.display())
    );
    assert_eq!(plan_import(&missing, &target).unwrap_err().code(), "STU180");
}

/// Against the real LoHuWiKa library and `lohuwika-libcheck`. Run by hand:
/// `LOHUWIKA_REPO=<LoHuWiKa checkout> LOHUWIKA_BIN=<checkout>/target/release/lohuwika
/// cargo test --release -p studio-core --test library -- --ignored`.
#[test]
#[ignore = "needs an LoHuWiKa checkout with built lohuwika-libcheck (LOHUWIKA_REPO, LOHUWIKA_BIN)"]
fn real_libcheck_marks_negative_resistance() {
    let repo = PathBuf::from(std::env::var_os("LOHUWIKA_REPO").expect("LOHUWIKA_REPO"));
    let library = scan_library(&repo.join("library")).unwrap();
    assert!(library.unreadable.is_empty(), "{:?}", library.unreadable);
    let resistor = library
        .parts
        .iter()
        .find(|part| part.id == "generic_resistor")
        .unwrap();
    let mut doc = PartDoc::open(&resistor.file).unwrap();
    let index = doc
        .fields()
        .iter()
        .position(|field| field.name == "resistance")
        .unwrap();
    let mut live = LiveCheck::new(Arc::new(CliChecker::new(None)));
    live.check_now(Instant::now());
    live.wait(Duration::from_secs(10), || CheckJob::of(&doc));
    let report = live.result().unwrap().as_ref().unwrap();
    assert!(report.fields.iter().all(Vec::is_empty), "{report:?}");
    assert!(report.other.iter().all(|d| !d.is_error()), "{report:?}");

    doc.set_value(index, "-1");
    live.changed(Instant::now());
    live.wait(Duration::from_secs(10), || CheckJob::of(&doc));
    let report = live.result().unwrap().as_ref().unwrap();
    assert_eq!(report.fields[index][0].code, "E0033", "{report:?}");
    // A part with a curve: the data file is copied with the part.
    let load = library
        .parts
        .iter()
        .find(|part| part.id == "generic_load_custom")
        .unwrap();
    let doc = PartDoc::open(&load.file).unwrap();
    live.check_now(Instant::now());
    live.wait(Duration::from_secs(10), || CheckJob::of(&doc));
    let report = live.result().unwrap().as_ref().unwrap();
    assert!(report.other.iter().all(|d| !d.is_error()), "{report:?}");
    assert!(matches!(
        curve_preview(load.file.parent().unwrap(), &doc.curves()[0]),
        CurvePreview::Plot(_)
    ));
}
