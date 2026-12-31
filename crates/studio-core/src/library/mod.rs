// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Part libraries (studio#018): browse, edit, check with `lohuwika-libcheck`,
//! import. Studio only reads and writes the TOML files; all format rules stay
//! in `lohuwika-libcheck`.

mod check;
mod curve;
mod import;
mod live;
mod part;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{ENGINE_PROGRAM, ENGINE_PROGRAM_OLD, Error};

pub use check::{
    CliChecker, Diagnostic, LIBCHECK_PROGRAM, LIBCHECK_PROGRAM_OLD, LOHUWIKA_BIN_ENV, PartChecker,
    find_libcheck, parse_libcheck_json,
};
pub use curve::{CurvePreview, CurveRef, NEED_POINTS, curve_preview, read_curve};
pub use import::{Conflict, ImportPlan, ImportReport, Resolution, apply_import, plan_import};
pub use live::{CHECK_DELAY, CheckJob, CheckReport, LiveCheck, place_diagnostics};
pub use part::{ParamField, ParamKind, PartDoc, backup_path, validate_part_id};

/// Manifest of a library folder (LoHuWiKa `library/library.toml`).
pub const LIBRARY_MANIFEST: &str = "library.toml";

/// One part of a library, as listed in the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartInfo {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub compatible: Vec<String>,
    pub pins: Vec<String>,
    pub license: String,
    pub file: PathBuf,
}

/// Result of reading a library folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    pub dir: PathBuf,
    /// Sorted by category, then id.
    pub parts: Vec<PartInfo>,
    /// Part files that could not be read, with the reason.
    pub unreadable: Vec<(PathBuf, String)>,
}

/// Reads all parts of `dir`. With a `library.toml`, its `parts` patterns
/// decide the files; without, every `.toml` file below `dir` with a `[part]`
/// table is a part.
pub fn scan_library(dir: &Path) -> Result<Library, Error> {
    if !dir.is_dir() {
        return Err(Error::LibraryNotFound {
            path: dir.to_path_buf(),
        });
    }
    let (files, listed) = match manifest_patterns(dir) {
        Some(patterns) => (files_of_patterns(dir, &patterns), true),
        None => (toml_files_below(dir), false),
    };
    let mut library = Library {
        dir: dir.to_path_buf(),
        ..Library::default()
    };
    for file in files {
        match read_part_info(&file) {
            Ok(Some(part)) => library.parts.push(part),
            // Without a manifest, other TOML files are allowed in the folder.
            Ok(None) if !listed => {}
            Ok(None) => library
                .unreadable
                .push((file, "no [part] table with an id".to_string())),
            Err(reason) => library.unreadable.push((file, reason)),
        }
    }
    library
        .parts
        .sort_by(|a, b| (&a.category, &a.id).cmp(&(&b.category, &b.id)));
    Ok(library)
}

/// `Ok(None)`: valid TOML without `[part]` and `id`.
fn read_part_info(file: &Path) -> Result<Option<PartInfo>, String> {
    let text = fs::read_to_string(file).map_err(|error| error.to_string())?;
    let table = text
        .parse::<toml::Table>()
        .map_err(|error| error.message().to_string())?;
    let Some(part) = table.get("part").and_then(toml::Value::as_table) else {
        return Ok(None);
    };
    let Some(id) = part.get("id").and_then(toml::Value::as_str) else {
        return Ok(None);
    };
    let text_of = |key: &str| {
        part.get(key)
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let compatible = part
        .get("compatible")
        .and_then(toml::Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(toml::Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let pins = table
        .get("pins")
        .and_then(toml::Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|pin| pin.get("name").and_then(toml::Value::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    Ok(Some(PartInfo {
        id: id.to_string(),
        name: text_of("name"),
        category: text_of("category"),
        description: text_of("description"),
        compatible,
        pins,
        license: text_of("license"),
        file: file.to_path_buf(),
    }))
}

/// `parts` patterns of `dir/library.toml`; `None` without a usable manifest.
fn manifest_patterns(dir: &Path) -> Option<Vec<String>> {
    let text = fs::read_to_string(dir.join(LIBRARY_MANIFEST)).ok()?;
    let table = text.parse::<toml::Table>().ok()?;
    let parts = table.get("library")?.get("parts")?.as_array()?;
    Some(
        parts
            .iter()
            .filter_map(toml::Value::as_str)
            .map(str::to_string)
            .collect(),
    )
}

/// Files matching `patterns` (`*` and `?` only in the file name, as in the
/// LoHuWiKa library). A pattern with a wildcard in a folder name matches every
/// file below the fixed part whose name matches.
fn files_of_patterns(dir: &Path, patterns: &[String]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for pattern in patterns {
        let (folder, name) = pattern.rsplit_once('/').unwrap_or(("", pattern));
        if folder.contains(['*', '?']) {
            let fixed: Vec<&str> = folder
                .split('/')
                .take_while(|part| !part.contains(['*', '?']))
                .collect();
            let base = dir.join(fixed.join("/"));
            out.extend(
                toml_files_below(&base)
                    .into_iter()
                    .filter(|file| file_name_matches(file, name)),
            );
            continue;
        }
        let Ok(entries) = fs::read_dir(dir.join(folder)) else {
            continue;
        };
        let mut found: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_file() && file_name_matches(path, name))
            .collect();
        found.sort();
        out.extend(found);
    }
    out.dedup();
    out
}

fn file_name_matches(path: &Path, pattern: &str) -> bool {
    path.file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| glob_match(pattern.as_bytes(), name.as_bytes()))
}

/// `*` any text, `?` one character.
fn glob_match(pattern: &[u8], text: &[u8]) -> bool {
    match (pattern.split_first(), text.split_first()) {
        (None, None) => true,
        (Some((b'*', rest)), _) => {
            glob_match(rest, text) || (!text.is_empty() && glob_match(pattern, &text[1..]))
        }
        (Some((b'?', rest)), Some((_, text_rest))) => glob_match(rest, text_rest),
        (Some((p, rest)), Some((t, text_rest))) => p == t && glob_match(rest, text_rest),
        _ => false,
    }
}

/// Every `.toml` file below `dir` except the manifest, sorted.
fn toml_files_below(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension() == Some(OsStr::new("toml"))
                && !(current == dir && path.file_name() == Some(OsStr::new(LIBRARY_MANIFEST)))
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Search by id, `compatible` and description; case is ignored. An empty
/// query matches every part.
pub fn part_matches(part: &PartInfo, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    let hit = |text: &str| text.to_lowercase().contains(&query);
    hit(&part.id) || part.compatible.iter().any(|name| hit(name)) || hit(&part.description)
}

/// One level of the category tree. `category = "passive/resistor"` puts the
/// part below `passive` and `resistor`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CategoryNode {
    pub name: String,
    pub children: Vec<CategoryNode>,
    /// Indices into the part list.
    pub parts: Vec<usize>,
}

/// Tree of the parts `shown` (indices into `parts`), sorted by name. Parts
/// without category are under `(none)`.
pub fn category_tree(parts: &[PartInfo], shown: &[usize]) -> Vec<CategoryNode> {
    #[derive(Default)]
    struct Node {
        children: BTreeMap<String, Node>,
        parts: Vec<usize>,
    }
    fn convert(name: String, node: Node) -> CategoryNode {
        CategoryNode {
            name,
            children: node
                .children
                .into_iter()
                .map(|(name, child)| convert(name, child))
                .collect(),
            parts: node.parts,
        }
    }
    let mut root = Node::default();
    for &index in shown {
        let Some(part) = parts.get(index) else {
            continue;
        };
        let mut node = &mut root;
        let mut empty = true;
        for segment in part.category.split('/').filter(|s| !s.is_empty()) {
            node = node.children.entry(segment.to_string()).or_default();
            empty = false;
        }
        if empty {
            node = node.children.entry("(none)".to_string()).or_default();
        }
        node.parts.push(index);
    }
    convert(String::new(), root).children
}

/// Folders to search for the LoHuWiKa programs, in order: `lohuwika_path` (the
/// `lohuwika` program or its folder), `LOHUWIKA_BIN` (same), the folders of
/// `PATH`.
pub fn lohuwika_dirs(
    lohuwika_path: Option<&Path>,
    env: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Vec<PathBuf> {
    let mut out = explicit_dirs(lohuwika_path, env);
    out.extend(path_var.map(std::env::split_paths).into_iter().flatten());
    out
}

/// Folders given by the setting and `LOHUWIKA_BIN`: a folder as is, a program
/// file by its parent.
fn explicit_dirs(lohuwika_path: Option<&Path>, env: Option<&OsStr>) -> Vec<PathBuf> {
    [
        lohuwika_path.map(Path::to_path_buf),
        env.filter(|value| !value.is_empty()).map(PathBuf::from),
    ]
    .into_iter()
    .flatten()
    .filter_map(|path| {
        if path.is_dir() {
            Some(path)
        } else {
            path.parent().map(Path::to_path_buf)
        }
    })
    .collect()
}

/// Folders of the LoHuWiKa installation, in search order: of each program folder
/// itself (release archive) and up to two levels up (`target/release` of a
/// source checkout). `PATH` folders count only if they hold `lohuwika` or
/// `lohuwika-libcheck`.
pub(crate) fn install_folders(
    lohuwika_path: Option<&Path>,
    env: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Vec<PathBuf> {
    let has_program = |dir: &PathBuf| {
        [
            ENGINE_PROGRAM,
            LIBCHECK_PROGRAM,
            ENGINE_PROGRAM_OLD,
            LIBCHECK_PROGRAM_OLD,
        ]
        .iter()
        .any(|name| dir.join(exe_name(name)).is_file())
    };
    explicit_dirs(lohuwika_path, env)
        .into_iter()
        .chain(
            path_var
                .map(std::env::split_paths)
                .into_iter()
                .flatten()
                .filter(has_program),
        )
        .flat_map(|dir| {
            dir.ancestors()
                .take(3)
                .map(Path::to_path_buf)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `library/` folder of the LoHuWiKa installation ([`install_folders`]).
pub fn find_installed_library(
    lohuwika_path: Option<&Path>,
    env: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Option<PathBuf> {
    install_folders(lohuwika_path, env, path_var)
        .into_iter()
        .map(|folder| folder.join("library"))
        .find(|candidate| candidate.join(LIBRARY_MANIFEST).is_file())
}

/// Program file name on this system (`.exe` on Windows).
pub(crate) fn exe_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// `path` is relative and has no `..`: data files of a part (curves) are
/// copied only then.
pub(crate) fn is_plain_relative(path: &Path) -> bool {
    !path.is_absolute()
        && !path
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
}
