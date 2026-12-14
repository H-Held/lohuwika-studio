// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Own minimal KiCad reader (studio#003). Inputs are written by hand for this
//! ticket; no KiCad test file is copied.

use std::fs;
use std::path::Path;

use studio_core::{ImportButton, KicadKind, Project, import_files, read_kicad};

#[test]
fn reads_schematic_kind_version_and_title() {
    let text = "(kicad_sch\n  (version 20250114)\n  (generator \"hand\")\n  (title_block\n    (title \"Fan (PWM) control\")\n    (rev \"1\"))\n  (lib_symbols (version 1))\n)\n";
    let info = read_kicad(KicadKind::Schematic, text.as_bytes()).unwrap();
    assert_eq!(info.kind, KicadKind::Schematic);
    assert_eq!(info.version.as_deref(), Some("20250114"));
    assert_eq!(info.title.as_deref(), Some("Fan (PWM) control"));
}

#[test]
fn reads_pcb_without_version_or_title() {
    let info = read_kicad(KicadKind::Pcb, b"\xef\xbb\xbf  (kicad_pcb)").unwrap();
    assert_eq!(info.kind, KicadKind::Pcb);
    assert_eq!(info.version, None);
    assert_eq!(info.title, None);
}

#[test]
fn reads_escaped_quotes_and_brackets_in_strings() {
    let text = "(kicad_sch (title_block (title \"a \\\" ) b\")) (x \"((\"))";
    let info = read_kicad(KicadKind::Schematic, text.as_bytes()).unwrap();
    assert_eq!(info.title.as_deref(), Some("a \\\" ) b"));
}

#[test]
fn reads_project_json_object() {
    let info = read_kicad(
        KicadKind::Project,
        br#"{"meta": {"filename": "fan.kicad_pro", "version": 3}, "sheets": []}"#,
    )
    .unwrap();
    assert_eq!(info.kind, KicadKind::Project);
    assert_eq!(info.version.as_deref(), Some("3"));
    let info = read_kicad(KicadKind::Project, b"{}").unwrap();
    assert_eq!(info.version, None);
}

#[track_caller]
fn reason(kind: KicadKind, bytes: &[u8]) -> String {
    match read_kicad(kind, bytes) {
        Ok(info) => unreachable!("expected an error, got {info:?}"),
        Err(reason) => reason,
    }
}

#[test]
fn rejects_with_reasons() {
    let schematic = KicadKind::Schematic;
    assert_eq!(reason(schematic, b""), "file is empty");
    assert_eq!(
        reason(schematic, b"(kicad_pcb)"),
        "expected '(kicad_sch' at start"
    );
    assert_eq!(
        reason(schematic, b"(kicad_schematic)"),
        "expected '(kicad_sch' at start"
    );
    assert_eq!(
        reason(schematic, b"kicad_sch"),
        "expected '(kicad_sch' at start"
    );
    assert_eq!(
        reason(schematic, b"   \n"),
        "expected '(kicad_sch' at start"
    );
    assert_eq!(reason(schematic, b"(kicad_sch\0)"), "not text");
    assert_eq!(reason(schematic, b"(kicad_sch \xff\xfe)"), "not text");
    assert_eq!(
        reason(schematic, b"(kicad_sch (a)"),
        "unbalanced brackets at line 1"
    );
    assert_eq!(
        reason(schematic, b"(kicad_sch\n (a\n  (b)\n"),
        "unbalanced brackets at line 2"
    );
    assert_eq!(
        reason(schematic, b"(kicad_sch (a))\n)"),
        "unbalanced brackets at line 2"
    );
    assert_eq!(
        reason(schematic, b"(kicad_sch)\n(kicad_sch)"),
        "unbalanced brackets at line 2"
    );
    assert_eq!(
        reason(schematic, b"(kicad_sch (title \"open\n))"),
        "unterminated string at line 1"
    );
    assert_eq!(
        reason(KicadKind::Pcb, b"(kicad_sch)"),
        "expected '(kicad_pcb' at start"
    );
    assert_eq!(reason(KicadKind::Project, b""), "file is empty");
    assert_eq!(
        reason(KicadKind::Project, b"[1, 2]"),
        "expected a JSON object"
    );
    assert!(
        reason(KicadKind::Project, b"{\"a\": ").starts_with("invalid JSON: "),
        "{}",
        reason(KicadKind::Project, b"{\"a\": ")
    );
}

/// C6: the exact `STU021` texts, and nothing is copied.
#[test]
fn rejects_on_import_with_exact_stu021_texts() {
    let dir = tempfile::tempdir().unwrap();
    let project = Project::create(dir.path(), "p").unwrap();
    let source = dir.path().join("src");
    fs::create_dir(&source).unwrap();
    let files: [(&str, &[u8], &str); 4] = [
        ("empty.kicad_sch", b"", "file is empty"),
        (
            "wrong.kicad_sch",
            b"(kicad_pcb)\n",
            "expected '(kicad_sch' at start",
        ),
        ("binary.kicad_sch", b"(kicad_sch \0\x01\x02)", "not text"),
        (
            "open.kicad_sch",
            b"(kicad_sch (a)",
            "unbalanced brackets at line 1",
        ),
    ];
    let paths: Vec<_> = files
        .iter()
        .map(|(name, bytes, _)| {
            fs::write(source.join(name), bytes).unwrap();
            source.join(name)
        })
        .collect();
    let results = import_files(project.dir(), ImportButton::Kicad, &paths);
    for ((_, _, why), (result, path)) in files.iter().zip(results.iter().zip(&paths)) {
        let error = result.outcome.as_ref().unwrap_err();
        assert_eq!(error.code(), "STU021");
        assert_eq!(
            error.to_string(),
            format!(
                "cannot import '{}': not a valid KiCad schematic file ({why})",
                path.display()
            )
        );
    }
    assert_eq!(
        fs::read_dir(project.dir().join("kicad")).unwrap().count(),
        0
    );
    assert!(Path::new(&paths[0]).is_file());
}
