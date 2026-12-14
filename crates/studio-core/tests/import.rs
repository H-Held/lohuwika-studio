// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Import buttons (studio#003). All inputs are written by hand here.

use std::fs;
use std::path::{Path, PathBuf};

use studio_core::{
    Error, FileKind, IMPORT_LIMIT, ImportButton, Imported, KicadKind, Project, classify,
    import_files,
};

const SCHEMATIC: &str =
    "(kicad_sch (version 20250114) (generator \"hand\")\n  (title_block (title \"Amp\"))\n)\n";
const PCB: &str = "(kicad_pcb (version 20241229) (generator \"hand\"))\n";
const PROJECT: &str = "{\"meta\": {\"filename\": \"amp.kicad_pro\", \"version\": 3}}\n";
const CASE: &str = "* amplifier\nR1 in out 1k\n.end\n";

#[track_caller]
fn write(path: &Path, text: impl AsRef<[u8]>) {
    let result = match path.parent() {
        Some(parent) => fs::create_dir_all(parent).and_then(|()| fs::write(path, text)),
        None => fs::write(path, text),
    };
    if let Err(error) = result {
        unreachable!("cannot write '{}': {error}", path.display());
    }
}

#[track_caller]
fn ok<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => unreachable!("{error:?}"),
    }
}

/// New project `p` in a temporary folder, and a source folder `src`.
fn setup() -> (tempfile::TempDir, Project, PathBuf) {
    let dir = ok(tempfile::tempdir());
    let project = ok(Project::create(dir.path(), "p"));
    let source = dir.path().join("src");
    ok(fs::create_dir(&source));
    (dir, project, source)
}

#[track_caller]
fn imported(result: &Result<Imported, Error>) -> &Imported {
    ok(result.as_ref())
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = ok(fs::read_dir(dir))
        .map(|entry| ok(entry).file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn classify_accepts_by_extension_case_insensitive() {
    let cases = [
        ("A.KICAD_SCH", ImportButton::Kicad, "kicad"),
        ("x.kicad_pcb", ImportButton::Kicad, "kicad"),
        ("p.kicad_pro", ImportButton::Kicad, "kicad"),
        ("amp.cir", ImportButton::Case, "cases"),
        ("library.toml", ImportButton::Library, "libraries"),
        ("LIBRARY.TOML", ImportButton::Library, "libraries"),
        ("models.LIB", ImportButton::Library, "libraries"),
        ("op.sub", ImportButton::Library, "libraries"),
        ("q.mod", ImportButton::Library, "libraries"),
        ("amp.cir", ImportButton::Library, "libraries"),
        ("a.sp", ImportButton::Case, "cases"),
        ("a.net", ImportButton::Case, "cases"),
        ("a.Spice", ImportButton::Case, "cases"),
        ("amp.lohuwika.toml", ImportButton::Case, "cases"),
    ];
    for (name, button, folder) in cases {
        let kind = classify(Path::new(name), button).unwrap();
        assert_eq!(kind.folder(), folder, "{name}");
        assert_eq!(button.folder(), folder, "{name}");
    }
    assert_eq!(
        classify(Path::new("A.KICAD_SCH"), ImportButton::Kicad).unwrap(),
        FileKind::Kicad(KicadKind::Schematic)
    );
    assert_eq!(
        classify(Path::new("amp.cir"), ImportButton::Library).unwrap(),
        FileKind::SpiceLibrary
    );
    assert_eq!(
        classify(Path::new("amp.lohuwika.toml"), ImportButton::Case).unwrap(),
        FileKind::LoHuWiKaCase
    );
}

#[test]
fn classify_accepts_folder_with_library_toml() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("lib").join("library.toml"), "x = 1\n");
    assert_eq!(
        classify(&dir.path().join("lib"), ImportButton::Library).unwrap(),
        FileKind::LibraryFolder
    );
}

#[test]
fn classify_rejects_wrong_type_for_button() {
    let error = classify(Path::new("a.txt"), ImportButton::Kicad).unwrap_err();
    assert_eq!(error.code(), "STU020");
    assert_eq!(
        error.to_string(),
        "cannot import 'a.txt': unsupported file type 'txt' for KiCad"
    );
    let rejected = [
        (
            "a.kicad_sch",
            ImportButton::Case,
            "kicad_sch",
            "simulation case",
        ),
        ("a.kicad_sch", ImportButton::Library, "kicad_sch", "library"),
        ("amp.cir", ImportButton::Kicad, "cir", "KiCad"),
        ("other.toml", ImportButton::Library, "toml", "library"),
        ("other.toml", ImportButton::Case, "toml", "simulation case"),
        ("a.lib", ImportButton::Case, "lib", "simulation case"),
        ("README", ImportButton::Case, "", "simulation case"),
    ];
    for (name, button, extension, label) in rejected {
        let error = classify(Path::new(name), button).unwrap_err();
        assert_eq!(error.code(), "STU020", "{name}");
        assert_eq!(
            error.to_string(),
            format!("cannot import '{name}': unsupported file type '{extension}' for {label}")
        );
    }
}

#[test]
fn classify_rejects_folder_without_library_toml() {
    let dir = tempfile::tempdir().unwrap();
    let error = classify(dir.path(), ImportButton::Library).unwrap_err();
    assert_eq!(error.code(), "STU021");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot import '{}': not a valid LoHuWiKa library file (folder has no library.toml)",
            dir.path().display()
        )
    );
}

#[cfg(unix)]
fn mtime(path: &Path) -> std::time::SystemTime {
    ok(ok(fs::symlink_metadata(path)).modified())
}

#[cfg(not(unix))]
fn mtime(path: &Path) -> std::time::SystemTime {
    ok(ok(fs::metadata(path)).modified())
}

#[test]
fn copy_identical_and_source_unchanged() {
    let (_dir, project, source) = setup();
    let sch = source.join("amp.kicad_sch");
    let case = source.join("amp.cir");
    write(&sch, SCHEMATIC);
    // Bytes that are not UTF-8 are fine for SPICE files: copied as they are.
    let case_bytes = [CASE.as_bytes(), &[0xe9, b'\n']].concat();
    write(&case, &case_bytes);
    let before = (mtime(&sch), mtime(&case));

    let results = import_files(
        project.dir(),
        ImportButton::Kicad,
        std::slice::from_ref(&sch),
    );
    let target = &imported(&results[0].outcome).target;
    assert_eq!(*target, project.dir().join("kicad").join("amp.kicad_sch"));
    assert!(!imported(&results[0].outcome).renamed);
    assert_eq!(fs::read(target).unwrap(), SCHEMATIC.as_bytes());
    assert_eq!(results[0].line(), "amp.kicad_sch: imported");

    let results = import_files(
        project.dir(),
        ImportButton::Case,
        std::slice::from_ref(&case),
    );
    let target = &imported(&results[0].outcome).target;
    assert_eq!(*target, project.dir().join("cases").join("amp.cir"));
    assert_eq!(fs::read(target).unwrap(), case_bytes);

    assert_eq!(fs::read(&sch).unwrap(), SCHEMATIC.as_bytes());
    assert_eq!(fs::read(&case).unwrap(), case_bytes);
    assert_eq!((mtime(&sch), mtime(&case)), before);
    assert_eq!(names(&source), ["amp.cir", "amp.kicad_sch"]);
}

#[test]
fn copy_identical_all_kicad_kinds_and_cases() {
    let (_dir, project, source) = setup();
    let files = [
        ("a.kicad_sch", SCHEMATIC),
        ("a.kicad_pcb", PCB),
        ("a.kicad_pro", PROJECT),
    ];
    let paths: Vec<PathBuf> = files
        .iter()
        .map(|(name, text)| {
            write(&source.join(name), text);
            source.join(name)
        })
        .collect();
    let results = import_files(project.dir(), ImportButton::Kicad, &paths);
    for ((name, text), result) in files.iter().zip(&results) {
        assert_eq!(result.line(), format!("{name}: imported"));
        let target = project.dir().join("kicad").join(name);
        assert_eq!(fs::read_to_string(target).unwrap(), *text);
    }
    write(&source.join("amp.lohuwika.toml"), "name = \"amp\"\n");
    let results = import_files(
        project.dir(),
        ImportButton::Case,
        &[source.join("amp.lohuwika.toml")],
    );
    assert_eq!(results[0].line(), "amp.lohuwika.toml: imported");
}

#[test]
fn name_clash_keeps_existing_and_numbers_new() {
    let (_dir, project, source) = setup();
    let first = source.join("a.kicad_sch");
    write(&first, SCHEMATIC);
    let other = source.join("other").join("a.kicad_sch");
    let changed = SCHEMATIC.replace("Amp", "Amp two");
    write(&other, &changed);

    import_files(
        project.dir(),
        ImportButton::Kicad,
        std::slice::from_ref(&first),
    );
    let results = import_files(
        project.dir(),
        ImportButton::Kicad,
        std::slice::from_ref(&other),
    );
    let second = imported(&results[0].outcome);
    assert!(second.renamed);
    assert_eq!(
        second.target,
        project.dir().join("kicad").join("a (2).kicad_sch")
    );
    assert_eq!(results[0].line(), "a.kicad_sch: renamed to a (2).kicad_sch");
    let kicad = project.dir().join("kicad");
    assert_eq!(
        fs::read_to_string(kicad.join("a.kicad_sch")).unwrap(),
        SCHEMATIC
    );
    assert_eq!(
        fs::read_to_string(kicad.join("a (2).kicad_sch")).unwrap(),
        changed
    );

    let results = import_files(project.dir(), ImportButton::Kicad, &[first]);
    assert_eq!(results[0].line(), "a.kicad_sch: renamed to a (3).kicad_sch");
    assert_eq!(
        names(&kicad),
        ["a (2).kicad_sch", "a (3).kicad_sch", "a.kicad_sch"]
    );
}

#[test]
fn name_clash_keeps_compound_extension() {
    let (_dir, project, source) = setup();
    let file = source.join("amp.lohuwika.toml");
    write(&file, "name = \"amp\"\n");
    import_files(
        project.dir(),
        ImportButton::Case,
        std::slice::from_ref(&file),
    );
    let results = import_files(project.dir(), ImportButton::Case, &[file]);
    assert_eq!(
        results[0].line(),
        "amp.lohuwika.toml: renamed to amp (2).lohuwika.toml"
    );
}

#[test]
fn library_folder_copied_with_subfolders() {
    let (_dir, project, source) = setup();
    let lib = source.join("mylib");
    write(&lib.join("library.toml"), "name = \"mylib\"\n");
    write(&lib.join("passive").join("r.toml"), "[part]\nid = \"r\"\n");
    write(&lib.join("curves").join("d.csv"), "0,0\n1,1\n");

    let results = import_files(
        project.dir(),
        ImportButton::Library,
        &[lib.join("library.toml")],
    );
    assert_eq!(results[0].line(), "library.toml: imported");
    let target = project.dir().join("libraries").join("mylib");
    assert_eq!(imported(&results[0].outcome).target, target);
    assert_eq!(imported(&results[0].outcome).kind, FileKind::LibraryFolder);
    for file in ["library.toml", "passive/r.toml", "curves/d.csv"] {
        assert_eq!(
            fs::read(target.join(file)).unwrap(),
            fs::read(lib.join(file)).unwrap(),
            "{file}"
        );
    }

    // Second import of the folder itself: renamed, first copy unchanged.
    let results = import_files(project.dir(), ImportButton::Library, &[lib]);
    assert_eq!(results[0].line(), "mylib: renamed to mylib (2)");
    assert_eq!(
        names(&project.dir().join("libraries")),
        ["mylib", "mylib (2)"]
    );
}

#[test]
fn library_spice_file_lands_in_libraries() {
    let (_dir, project, source) = setup();
    write(&source.join("op.sub"), ".subckt op a b\n.ends\n");
    let results = import_files(
        project.dir(),
        ImportButton::Library,
        &[source.join("op.sub")],
    );
    assert_eq!(results[0].line(), "op.sub: imported");
    assert!(project.dir().join("libraries").join("op.sub").is_file());
}

#[test]
fn library_folder_that_contains_the_project_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("library.toml"), "x = 1\n");
    let project = Project::create(dir.path(), "p").unwrap();
    let results = import_files(
        project.dir(),
        ImportButton::Library,
        &[dir.path().join("library.toml")],
    );
    let error = results[0].outcome.as_ref().unwrap_err();
    assert_eq!(error.code(), "STU021");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot import '{}': not a valid LoHuWiKa library file (folder contains the project)",
            dir.path().display()
        )
    );
    assert!(names(&project.dir().join("libraries")).is_empty());
}

#[test]
fn bad_file_does_not_stop_the_others() {
    let (_dir, project, source) = setup();
    write(&source.join("a.kicad_sch"), SCHEMATIC);
    write(&source.join("bad.kicad_sch"), "(kicad_pcb)\n");
    write(&source.join("b.kicad_pcb"), PCB);
    let paths = ["a.kicad_sch", "bad.kicad_sch", "b.kicad_pcb"].map(|name| source.join(name));
    let results = import_files(project.dir(), ImportButton::Kicad, &paths);
    assert_eq!(results[0].line(), "a.kicad_sch: imported");
    assert_eq!(
        results[1].line(),
        format!(
            "bad.kicad_sch: rejected: error STU021: cannot import '{}': not a valid KiCad schematic file (expected '(kicad_sch' at start)",
            paths[1].display()
        )
    );
    assert_eq!(results[2].line(), "b.kicad_pcb: imported");
    assert_eq!(
        names(&project.dir().join("kicad")),
        ["a.kicad_sch", "b.kicad_pcb"]
    );
}

#[test]
fn rejects_empty_and_invalid_cases() {
    let (_dir, project, source) = setup();
    write(&source.join("empty.cir"), "");
    write(&source.join("bad.lohuwika.toml"), "name = \n");
    write(&source.join("empty.lohuwika.toml"), "");
    let paths =
        ["empty.cir", "bad.lohuwika.toml", "empty.lohuwika.toml"].map(|name| source.join(name));
    let results = import_files(project.dir(), ImportButton::Case, &paths);
    let texts: Vec<String> = results
        .iter()
        .map(|result| result.outcome.as_ref().unwrap_err().to_string())
        .collect();
    assert_eq!(
        texts[0],
        format!(
            "cannot import '{}': not a valid SPICE netlist file (file is empty)",
            paths[0].display()
        )
    );
    assert!(
        texts[1].starts_with(&format!(
            "cannot import '{}': not a valid LoHuWiKa case file (",
            paths[1].display()
        )),
        "{}",
        texts[1]
    );
    assert_eq!(
        texts[2],
        format!(
            "cannot import '{}': not a valid LoHuWiKa case file (file is empty)",
            paths[2].display()
        )
    );
    for result in &results {
        assert_eq!(result.outcome.as_ref().unwrap_err().code(), "STU021");
    }
    assert!(names(&project.dir().join("cases")).is_empty());
}

#[test]
fn rejects_missing_source_with_read_error() {
    let (_dir, project, source) = setup();
    let missing = source.join("gone.cir");
    let results = import_files(
        project.dir(),
        ImportButton::Case,
        std::slice::from_ref(&missing),
    );
    let error = results[0].outcome.as_ref().unwrap_err();
    assert_eq!(error.code(), "STU023");
    // The OS text differs between systems; Linux and macOS give this one.
    let reason = if cfg!(unix) {
        "No such file or directory (os error 2)".to_string()
    } else {
        fs::metadata(&missing).unwrap_err().to_string()
    };
    assert_eq!(
        error.to_string(),
        format!(
            "cannot import '{}': cannot read: {reason}",
            missing.display()
        )
    );
}

#[cfg(unix)]
#[test]
fn symlink_copied_as_file() {
    let (_dir, project, source) = setup();
    let real = source.join("real.cir");
    write(&real, CASE);
    let link = source.join("link.cir");
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let results = import_files(
        project.dir(),
        ImportButton::Case,
        std::slice::from_ref(&link),
    );
    assert_eq!(results[0].line(), "link.cir: imported");
    let target = project.dir().join("cases").join("link.cir");
    let metadata = fs::symlink_metadata(&target).unwrap();
    assert!(metadata.file_type().is_file());
    assert!(!metadata.file_type().is_symlink());
    assert_eq!(fs::read_to_string(&target).unwrap(), CASE);
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&real).unwrap(), CASE);
}

#[cfg(unix)]
#[test]
fn symlink_copied_as_file_inside_library_folder() {
    let (_dir, project, source) = setup();
    let lib = source.join("lib");
    write(&lib.join("library.toml"), "x = 1\n");
    write(&source.join("outside.lib"), ".model d d\n");
    std::os::unix::fs::symlink(source.join("outside.lib"), lib.join("d.lib")).unwrap();
    let results = import_files(project.dir(), ImportButton::Library, &[lib]);
    assert_eq!(results[0].line(), "lib: imported");
    let target = project.dir().join("libraries").join("lib").join("d.lib");
    assert!(fs::symlink_metadata(&target).unwrap().file_type().is_file());
    assert_eq!(fs::read_to_string(target).unwrap(), ".model d d\n");
}

#[test]
fn too_large_rejected_before_copy() {
    let (_dir, project, source) = setup();
    let big = source.join("big.cir");
    // Sparse file: no 257 MiB are written to the disk.
    fs::File::create(&big)
        .unwrap()
        .set_len(IMPORT_LIMIT + 1024 * 1024)
        .unwrap();
    let results = import_files(
        project.dir(),
        ImportButton::Case,
        std::slice::from_ref(&big),
    );
    let error = results[0].outcome.as_ref().unwrap_err();
    assert_eq!(error.code(), "STU022");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot import '{}': file is larger than 256 MiB",
            big.display()
        )
    );
    assert!(names(&project.dir().join("cases")).is_empty());
}

#[test]
fn too_large_library_folder_rejected_before_copy() {
    let (_dir, project, source) = setup();
    let lib = source.join("lib");
    write(&lib.join("library.toml"), "x = 1\n");
    for name in ["a.lib", "b.lib"] {
        fs::File::create(lib.join(name))
            .unwrap()
            .set_len(IMPORT_LIMIT / 2 + 1)
            .unwrap();
    }
    let results = import_files(
        project.dir(),
        ImportButton::Library,
        std::slice::from_ref(&lib),
    );
    let error = results[0].outcome.as_ref().unwrap_err();
    assert_eq!(error.code(), "STU022");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot import '{}': file is larger than 256 MiB",
            lib.display()
        )
    );
    assert!(names(&project.dir().join("libraries")).is_empty());
}

#[test]
fn exactly_at_limit_is_not_too_large() {
    let (_dir, project, source) = setup();
    let file = source.join("edge.cir");
    fs::File::create(&file)
        .unwrap()
        .set_len(IMPORT_LIMIT)
        .unwrap();
    let results = import_files(project.dir(), ImportButton::Case, &[file]);
    assert_eq!(results[0].line(), "edge.cir: imported");
    let target = project.dir().join("cases").join("edge.cir");
    assert_eq!(fs::metadata(target).unwrap().len(), IMPORT_LIMIT);
}

/// True when a file can still be created in `dir`, as for root despite
/// mode 0o555 (studio#023). The probe file is removed again.
#[cfg(unix)]
fn dir_is_writable(dir: &Path) -> bool {
    let probe = dir.join(".studio-write-probe");
    match fs::File::create(&probe) {
        Ok(_) => {
            let removed = fs::remove_file(&probe);
            assert!(removed.is_ok(), "cannot remove probe: {removed:?}");
            true
        }
        Err(_) => false,
    }
}

#[cfg(unix)]
#[test]
fn target_not_writable_gives_stu014_and_source_untouched() {
    use std::os::unix::fs::PermissionsExt;

    let (_dir, project, source) = setup();
    let file = source.join("amp.cir");
    write(&file, CASE);
    let cases = project.dir().join("cases");
    fs::set_permissions(&cases, fs::Permissions::from_mode(0o555)).unwrap();
    if dir_is_writable(&cases) {
        println!("skipped: file writable (root?)");
        fs::set_permissions(&cases, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let results = import_files(
        project.dir(),
        ImportButton::Case,
        std::slice::from_ref(&file),
    );
    fs::set_permissions(&cases, fs::Permissions::from_mode(0o755)).unwrap();
    let error = results[0].outcome.as_ref().unwrap_err();
    assert_eq!(error.code(), "STU014");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot write '{}': Permission denied (os error 13)",
            cases.join("amp.cir").display()
        )
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), CASE);
    assert!(names(&cases).is_empty());
}

#[test]
fn library_toml_missing_copies_nothing() {
    let (_dir, project, source) = setup();
    write(&source.join("other.lib"), ".model d d\n");
    let missing = source.join("library.toml");
    let results = import_files(project.dir(), ImportButton::Library, &[missing]);
    let error = results[0].outcome.as_ref().unwrap_err();
    assert_eq!(error.code(), "STU023");
    assert!(names(&project.dir().join("libraries")).is_empty());
}
