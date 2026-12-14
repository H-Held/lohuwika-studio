// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use studio_core::{Error, PROJECT_FILE, PROJECT_FOLDERS, Project, validate_name};

/// Every file and folder below `dir` with the file contents, for unchanged
/// checks.
fn try_snapshot(dir: &Path) -> std::io::Result<BTreeMap<String, Option<Vec<u8>>>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(&current)? {
            let path = entry?.path();
            let key = path
                .strip_prefix(dir)
                .map_err(std::io::Error::other)?
                .to_string_lossy()
                .into_owned();
            if path.is_dir() {
                out.insert(key, None);
                stack.push(path);
            } else {
                out.insert(key, Some(fs::read(&path)?));
            }
        }
    }
    Ok(out)
}

#[track_caller]
fn snapshot(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    match try_snapshot(dir) {
        Ok(snapshot) => snapshot,
        Err(error) => unreachable!("cannot read '{}': {error}", dir.display()),
    }
}

#[track_caller]
fn assert_error(result: Result<Project, Error>, code: &str, text: &str) {
    match result {
        Ok(project) => unreachable!("expected {code}, got {project:?}"),
        Err(error) => {
            assert_eq!(error.code(), code);
            assert_eq!(error.to_string(), text);
        }
    }
}

#[test]
fn creates_folders_and_project_file() {
    let parent = tempfile::tempdir().unwrap();
    let project = Project::create(parent.path(), "Fan control").unwrap();
    let dir = parent.path().join("Fan control");
    assert_eq!(project.dir(), dir);
    assert_eq!(project.name(), "Fan control");
    for folder in PROJECT_FOLDERS {
        assert!(dir.join(folder).is_dir(), "{folder}");
    }
    let table: toml::Table = fs::read_to_string(dir.join(PROJECT_FILE))
        .unwrap()
        .parse()
        .unwrap();
    let keys: Vec<&str> = table.keys().map(String::as_str).collect();
    assert_eq!(keys, ["created", "name", "studio_project_format"]);
    assert_eq!(table["studio_project_format"].as_str(), Some("1.0"));
    assert_eq!(table["name"].as_str(), Some("Fan control"));
    let created = table["created"].as_str().unwrap();
    assert_eq!(project.created(), Some(created));
    let bytes = created.as_bytes();
    assert!(
        bytes.len() == 10
            && bytes[4] == b'-'
            && bytes[7] == b'-'
            && created.replace('-', "").bytes().all(|b| b.is_ascii_digit()),
        "{created}"
    );
}

#[test]
fn creates_into_existing_empty_folder() {
    let parent = tempfile::tempdir().unwrap();
    fs::create_dir(parent.path().join("empty")).unwrap();
    let project = Project::create(parent.path(), "empty").unwrap();
    assert_eq!(project.name(), "empty");
    assert!(project.dir().join(PROJECT_FILE).is_file());
}

#[test]
fn no_extra_files_are_made() {
    let parent = tempfile::tempdir().unwrap();
    Project::create(parent.path(), "p").unwrap();
    let mut expected: Vec<String> = PROJECT_FOLDERS
        .iter()
        .map(|folder| Path::new("p").join(folder).to_string_lossy().into_owned())
        .collect();
    expected.push("p".to_string());
    expected.push(
        Path::new("p")
            .join(PROJECT_FILE)
            .to_string_lossy()
            .into_owned(),
    );
    expected.sort();
    let found: Vec<String> = snapshot(parent.path()).into_keys().collect();
    assert_eq!(found, expected);
}

#[test]
fn opens_and_makes_missing_folder_again() {
    let parent = tempfile::tempdir().unwrap();
    let created = Project::create(parent.path(), "p").unwrap();
    let dir = created.dir().to_path_buf();
    fs::write(dir.join("cases").join("note.txt"), b"keep me").unwrap();
    fs::remove_dir(dir.join("results")).unwrap();
    let before = snapshot(&dir);

    let opened = Project::open(&dir).unwrap();
    assert_eq!(opened, created);
    assert!(dir.join("results").is_dir());
    let mut after = snapshot(&dir);
    assert_eq!(after.remove("results"), Some(None));
    assert_eq!(after, before);
    assert_eq!(opened.folders(), PROJECT_FOLDERS.map(|f| dir.join(f)));
}

#[test]
fn opens_minor_format_and_keeps_unknown_keys() {
    let dir = tempfile::tempdir().unwrap();
    let text = "studio_project_format = \"1.7\"\nname = \"later\"\nextra = 1\n";
    fs::write(dir.path().join(PROJECT_FILE), text).unwrap();
    let project = Project::open(dir.path()).unwrap();
    assert_eq!(project.name(), "later");
    assert_eq!(project.created(), None);
    assert_eq!(
        fs::read_to_string(dir.path().join(PROJECT_FILE)).unwrap(),
        text
    );
}

#[test]
fn open_rejects_format_major() {
    let dir = tempfile::tempdir().unwrap();
    let text = "studio_project_format = \"2.0\"\nname = \"p\"\n";
    fs::write(dir.path().join(PROJECT_FILE), text).unwrap();
    let before = snapshot(dir.path());
    assert_error(
        Project::open(dir.path()),
        "STU013",
        "project format 2.0 is not supported, supported formats are 1.x",
    );
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn open_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("cases")).unwrap();
    let before = snapshot(dir.path());
    assert_error(
        Project::open(dir.path()),
        "STU012",
        &format!(
            "'{}' is not an LoHuWiKa Studio project (studio-project.toml missing)",
            dir.path().display()
        ),
    );
    assert_eq!(snapshot(dir.path()), before);
}

#[test]
fn open_broken_project_file() {
    let base = format!(
        "'{}' is not an LoHuWiKa Studio project (studio-project.toml missing)",
        "{dir}"
    );
    for (text, reason) in [
        (
            "name = ",
            "string values must be quoted, expected literal string",
        ),
        ("studio_project_format = \"1.0\"\n", "no 'name'"),
        ("name = \"p\"\n", "no 'studio_project_format'"),
        (
            "studio_project_format = \"1\"\nname = \"p\"\n",
            "invalid version '1', expected MAJOR.MINOR",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(PROJECT_FILE), text).unwrap();
        let expected = format!(
            "{} : {reason}",
            base.replace("{dir}", &dir.path().display().to_string())
        );
        let error = Project::open(dir.path()).unwrap_err();
        assert_eq!(error.code(), "STU012", "{text}");
        assert_eq!(error.to_string(), expected, "{text}");
        assert!(!dir.path().join("cases").exists(), "{text}");
    }
}

#[test]
fn name_accepts_valid_names() {
    let long = "x".repeat(64);
    for name in [
        "a",
        long.as_str(),
        "My-Proj_1 b",
        "Lüfter 2",
        "CONSOLE",
        "COM10",
    ] {
        assert_eq!(validate_name(name), Ok(()), "{name}");
    }
}

#[test]
fn name_rejects_invalid_names() {
    let long = "x".repeat(65);
    for name in [
        "",
        long.as_str(),
        "a/b",
        "a\\b",
        " a",
        "a ",
        "a.b",
        "CON",
        "nul",
        "Com1",
        "lpt9",
    ] {
        let error = validate_name(name).unwrap_err();
        assert_eq!(error.code(), "STU010", "{name}");
        assert_eq!(
            error.to_string(),
            format!(
                "invalid project name '{name}': use 1 to 64 letters, digits, '-', '_' or space"
            )
        );
    }
}

#[test]
fn create_rejects_invalid_name_and_writes_nothing() {
    let parent = tempfile::tempdir().unwrap();
    assert_error(
        Project::create(parent.path(), "a/b"),
        "STU010",
        "invalid project name 'a/b': use 1 to 64 letters, digits, '-', '_' or space",
    );
    assert!(snapshot(parent.path()).is_empty());
}

#[test]
fn create_nonempty_folder_is_rejected() {
    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("p");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("old.txt"), b"old").unwrap();
    let before = snapshot(parent.path());
    assert_error(
        Project::create(parent.path(), "p"),
        "STU011",
        &format!("cannot create project: '{}' is not empty", dir.display()),
    );
    assert_eq!(snapshot(parent.path()), before);
}

#[test]
fn create_nonempty_existing_project_is_rejected() {
    let parent = tempfile::tempdir().unwrap();
    Project::create(parent.path(), "p").unwrap();
    let before = snapshot(parent.path());
    assert_error(
        Project::create(parent.path(), "p"),
        "STU011",
        &format!(
            "cannot create project: '{}' is not empty",
            parent.path().join("p").display()
        ),
    );
    assert_eq!(snapshot(parent.path()), before);
}

#[test]
fn create_nonempty_when_name_is_a_file() {
    let parent = tempfile::tempdir().unwrap();
    fs::write(parent.path().join("p"), b"file").unwrap();
    let before = snapshot(parent.path());
    assert_error(
        Project::create(parent.path(), "p"),
        "STU011",
        &format!(
            "cannot create project: '{}' is not empty",
            parent.path().join("p").display()
        ),
    );
    assert_eq!(snapshot(parent.path()), before);
}

/// True when a file can still be created in `dir`, as for root despite
/// mode 0o555. The probe file is removed again.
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

/// Parent folder without write permission. Unix only: Windows has no
/// read-only folders in this sense; see `readonly_parent_is_a_file`.
#[cfg(unix)]
#[test]
fn readonly_parent_leaves_nothing() {
    use std::os::unix::fs::PermissionsExt;

    let parent = tempfile::tempdir().unwrap();
    let locked = parent.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    // As root (Docker, many CI runners) a read-only folder stays writable;
    // the write error cannot occur there (studio#023, TC-023-3).
    if dir_is_writable(&locked) {
        println!("skipped: file writable (root?)");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let result = Project::create(&locked, "p");
    // Restore, so the temporary folder can be removed.
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    let error = result.unwrap_err();
    assert_eq!(error.code(), "STU014");
    let dir = locked.join("p");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot write '{}': Permission denied (os error 13)",
            dir.display()
        )
    );
    assert!(!dir.exists());
}

/// Read-only existing project folder: the folders made before the failure
/// are removed again, the folder itself stays.
#[cfg(unix)]
#[test]
fn readonly_parent_removes_only_own_folders() {
    use std::os::unix::fs::PermissionsExt;

    let parent = tempfile::tempdir().unwrap();
    let dir = parent.path().join("p");
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    // As root the folder stays writable; see `readonly_parent_leaves_nothing`
    // (TC-023-3).
    if dir_is_writable(&dir) {
        println!("skipped: file writable (root?)");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let result = Project::create(parent.path(), "p");
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    let error = result.unwrap_err();
    assert_eq!(error.code(), "STU014");
    assert_eq!(
        error.to_string(),
        format!(
            "cannot write '{}': Permission denied (os error 13)",
            dir.join("netlists").display()
        )
    );
    assert!(dir.is_dir());
    assert!(snapshot(&dir).is_empty());
}

#[test]
fn readonly_parent_is_a_file() {
    let parent = tempfile::tempdir().unwrap();
    let file = parent.path().join("file");
    fs::write(&file, b"x").unwrap();
    let error = Project::create(&file, "p").unwrap_err();
    assert_eq!(error.code(), "STU014");
    let prefix = format!("cannot write '{}': ", file.join("p").display());
    assert!(error.to_string().starts_with(&prefix), "{error}");
    assert_eq!(fs::read(&file).unwrap(), b"x");
    assert_eq!(snapshot(parent.path()).len(), 1);
}
