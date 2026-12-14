// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::fs;
use std::path::PathBuf;

use studio_core::{RECENT_MAX, Recent, RecentEntry};

#[test]
fn keeps_ten_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config").join("studio-recent.toml");
    let mut recent = Recent::default();
    for i in 0..11 {
        recent.add(PathBuf::from(format!("/projects/p{i}")));
    }
    let expected: Vec<PathBuf> = (1..11)
        .rev()
        .map(|i| PathBuf::from(format!("/projects/p{i}")))
        .collect();
    assert_eq!(recent.paths(), expected);
    assert_eq!(recent.paths().len(), RECENT_MAX);

    recent.add(PathBuf::from("/projects/p5"));
    assert_eq!(recent.paths()[0], PathBuf::from("/projects/p5"));
    assert_eq!(recent.paths().len(), RECENT_MAX);
    assert_eq!(
        recent.paths().iter().filter(|p| p.ends_with("p5")).count(),
        1
    );

    recent.save(&file).unwrap();
    assert_eq!(Recent::load(&file), recent);
}

#[test]
fn keeps_paths_with_quotes_and_backslashes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("studio-recent.toml");
    let mut recent = Recent::default();
    recent.add(PathBuf::from(r#"C:\Users\a "b"\proj"#));
    recent.save(&file).unwrap();
    assert_eq!(Recent::load(&file), recent);
}

#[test]
fn missing_and_broken_files() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    fs::create_dir(&project).unwrap();
    let gone = dir.path().join("gone");

    let mut recent = Recent::default();
    recent.add(gone.clone());
    recent.add(project.clone());
    assert_eq!(
        recent.entries(),
        [
            RecentEntry {
                path: project.clone(),
                found: true
            },
            RecentEntry {
                path: gone.clone(),
                found: false
            },
        ]
    );

    recent.remove(&project);
    assert_eq!(recent.paths(), std::slice::from_ref(&gone));
    assert!(project.is_dir(), "remove must not delete from disk");

    let missing = dir.path().join("none.toml");
    assert_eq!(Recent::load(&missing), Recent::default());
    assert!(!missing.exists());

    for text in ["projects = [", "projects = 3", "other = [\"x\"]", "\u{0}"] {
        let broken = dir.path().join("broken.toml");
        fs::write(&broken, text).unwrap();
        assert_eq!(Recent::load(&broken), Recent::default(), "{text}");
        assert_eq!(fs::read_to_string(&broken).unwrap(), text);
    }
}

#[test]
fn save_to_unwritable_place_gives_error() {
    let dir = tempfile::tempdir().unwrap();
    let file_as_parent = dir.path().join("file");
    fs::write(&file_as_parent, b"x").unwrap();
    let error = Recent::default()
        .save(&file_as_parent.join("studio-recent.toml"))
        .unwrap_err();
    assert_eq!(error.code(), "STU014");
    assert!(
        error
            .to_string()
            .starts_with(&format!("cannot write '{}': ", file_as_parent.display())),
        "{error}"
    );
    assert_eq!(fs::read(&file_as_parent).unwrap(), b"x");
}
