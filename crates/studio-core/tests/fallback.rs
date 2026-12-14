// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Fallbacks for the old names (before the rename to LoHuWiKa).

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use studio_core::{Recent, Settings, engine_env_with, find_engine, find_libcheck};

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn touch(dir: &Path, name: &str) -> std::io::Result<()> {
    fs::write(dir.join(exe(name)), "x")
}

#[test]
fn env_new_name_wins_old_name_is_read() {
    let get = |new: Option<&'static str>, old: Option<&'static str>| {
        move |name: &str| match name {
            "LOHUWIKA_BIN" => new.map(OsString::from),
            "MSPICE_BIN" => old.map(OsString::from), // alter-name-fallback
            _ => None,
        }
    };
    assert_eq!(
        engine_env_with(get(Some("new"), Some("old"))),
        Some("new".into())
    );
    assert_eq!(engine_env_with(get(None, Some("old"))), Some("old".into()));
    assert_eq!(
        engine_env_with(get(Some(""), Some("old"))),
        Some("old".into())
    );
    assert_eq!(engine_env_with(get(None, None)), None);
}

#[test]
fn engine_in_path_new_name_first_then_old() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a");
    let b = dir.path().join("b");
    fs::create_dir_all(&a).unwrap();
    fs::create_dir_all(&b).unwrap();
    touch(&a, "mspice").unwrap(); // alter-name-fallback
    let path = std::env::join_paths([&a, &b]).unwrap();
    assert_eq!(
        find_engine(None, None, Some(&path)).unwrap(),
        a.join(exe("mspice")) // alter-name-fallback
    );
    touch(&b, "lohuwika").unwrap();
    assert_eq!(
        find_engine(None, None, Some(&path)).unwrap(),
        b.join(exe("lohuwika"))
    );
}

#[test]
fn libcheck_new_name_first_then_old() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), "mspice-libcheck").unwrap(); // alter-name-fallback
    assert_eq!(
        find_libcheck(Some(dir.path()), None, None).unwrap(),
        dir.path().join(exe("mspice-libcheck")) // alter-name-fallback
    );
    touch(dir.path(), "lohuwika-libcheck").unwrap();
    assert_eq!(
        find_libcheck(Some(dir.path()), None, None).unwrap(),
        dir.path().join(exe("lohuwika-libcheck"))
    );
}

#[test]
fn settings_old_key_and_old_folder_are_read() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("mspice-studio"); // alter-name-fallback
    fs::create_dir_all(&old).unwrap();
    fs::write(
        old.join("studio-settings.toml"),
        "mspice_path = \"/old/bin\"\n", // alter-name-fallback
    )
    .unwrap();
    let file = dir
        .path()
        .join("lohuwika-studio")
        .join("studio-settings.toml");
    assert_eq!(Settings::load(&file).lohuwika_path, Some("/old/bin".into()));
    // New folder present: it wins, the old one is ignored.
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "lohuwika_path = \"/new/bin\"\n").unwrap();
    assert_eq!(Settings::load(&file).lohuwika_path, Some("/new/bin".into()));
}

#[test]
fn recent_list_is_read_from_old_folder() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("mspice-studio"); // alter-name-fallback
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("studio-recent.toml"), "projects = [\"/p/one\"]\n").unwrap();
    let file = dir
        .path()
        .join("lohuwika-studio")
        .join("studio-recent.toml");
    assert_eq!(Recent::load(&file).paths(), [Path::new("/p/one")]);
    assert!(!file.exists(), "reading must not write the new file");
}
