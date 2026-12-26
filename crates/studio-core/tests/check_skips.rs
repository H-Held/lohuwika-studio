// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! `scripts/check-skips.sh --list` (studio#040) with test output mixed into
//! result lines (studio#059). Unix only: the script needs bash and awk.

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check-skips.sh")
}

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/check-skips")
        .join(name)
}

/// Runs the script with a list of `names` and `log`: exit code and stdout.
fn check(names: &[&str], log: &Path) -> (i32, String) {
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("list.log");
    let text: String = names.iter().map(|n| format!("{n}: test\n")).collect();
    fs::write(&list, text).unwrap();
    let out = Command::new("bash")
        .arg(script())
        .arg("--list")
        .arg(&list)
        .arg(log)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

/// `check` on a log with `text` and a `test result:` line.
fn check_text(names: &[&str], text: &str) -> (i32, String) {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("test.log");
    fs::write(&log, format!("running 1 test\n{text}\ntest result: ok.\n")).unwrap();
    check(names, &log)
}

const NAME: &str = "compat::incompat_dialog_not_shown_for_missing_programs";

// R1, R3: the recorded log of 056's first full run. Another test's stderr is
// in front of `test <name> ... ok` on the same line. Before studio#059:
// `missing test in full run: <name>`, exit 1.
#[test]
fn recorded_stderr_before_result_counts() {
    let names = [
        NAME,
        "buttons_disabled_without_project_core_error",
        "compat::incompat_dialog_about_box_shows_versions",
        "chooser_trait_used_for_two_files",
        "compat::incompat_dialog_text_badge_and_details",
        "chooser_cancel_changes_nothing",
        "buttons_disabled_without_project",
    ];
    assert_eq!(
        check(&names, &data("interleaved-056.log")),
        (0, String::new())
    );
}

// R1: other text after the result word, or between `... ` and the result
// word (also with the result on the next line); ok, FAILED and ignored.
#[test]
fn mixed_result_lines_count() {
    for text in [
        "test a::b ... okerror STU060: x",
        "test a::b ... error STU060: x\nok",
        "test a::b ... error STU060: x\nmore stderr\nok",
        "test a::b ... error STU060: xok",
        "test a::b ... error STU060: x\nFAILED",
        "test a::b ... FAILEDerror STU060: x",
        "test a::b ... error STU060: x\nignored, needs the real engine",
        "error STU060: xtest a::b ... ignored, needs the real engine",
        "test a::b ... ok",
    ] {
        assert_eq!(check_text(&["a::b"], text), (0, String::new()), "{text}");
    }
    // Doc tests have spaces in their names.
    let doc = "src/lib.rs - f (line 3)";
    assert_eq!(
        check_text(&[doc], &format!("error STU060: xtest {doc} ... ok")),
        (0, String::new())
    );
}

// R2, R3: a test without a result is still missing: not in the log, named
// in other text only, or named without a result word.
#[test]
fn test_without_result_is_missing() {
    let missing = (1, "missing test in full run: a::c\n".to_string());
    for text in [
        "test a::b ... ok",
        "test a::b ... ok\nerror: a::c failed to start",
        "test a::b ... ok\ntest a::c ... error STU060: x",
        "test a::c ... error STU060: x\ntest a::b ... ok",
        "test x::a::c ... ok\ntest a::b ... ok",
    ] {
        assert_eq!(check_text(&["a::b", "a::c"], text), missing, "{text}");
    }
    // A name in two binaries needs two results.
    assert_eq!(check_text(&["a::c", "a::c"], "x test a::c ... ok"), missing);
    assert_eq!(
        check_text(&["a::c", "a::c"], "x test a::c ... ok\ntest a::c ... ok"),
        (0, String::new())
    );
}
