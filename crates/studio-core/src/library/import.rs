// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! Import parts from another folder into a library. Same id in both: the user
//! chooses keep, replace or rename. Nothing is overwritten without a backup.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

use super::part::{backup_path, validate_part_id};
use super::{PartInfo, scan_library};
use crate::Error;

/// Part of the source with the same id as a part of the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub incoming: PartInfo,
    pub existing: PartInfo,
    /// Both files have the same bytes.
    pub identical: bool,
}

/// What an import would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportPlan {
    pub target: PathBuf,
    pub source: PathBuf,
    /// Parts with ids new to the target.
    pub new_parts: Vec<PartInfo>,
    pub conflicts: Vec<Conflict>,
}

/// Choice for one conflict.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Resolution {
    /// Leave the target part as it is; the incoming part is not imported.
    #[default]
    Keep,
    /// Overwrite the target part; its old version goes to `<file>.bak`.
    Replace,
    /// Import the incoming part under a new id, as `<new id>.toml`.
    Rename(String),
}

/// Files written by an import.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub added: Vec<PathBuf>,
    pub replaced: Vec<PathBuf>,
    pub kept: Vec<String>,
}

/// Compares the parts of `source` with those of the library `target`.
pub fn plan_import(target: &Path, source: &Path) -> Result<ImportPlan, Error> {
    let existing = scan_library(target)?;
    let incoming = scan_library(source)?;
    let mut seen = BTreeSet::new();
    let mut plan = ImportPlan {
        target: target.to_path_buf(),
        source: source.to_path_buf(),
        new_parts: Vec::new(),
        conflicts: Vec::new(),
    };
    for part in incoming.parts {
        // The first part with an id wins inside the source.
        if !seen.insert(part.id.clone()) {
            continue;
        }
        match existing.parts.iter().find(|old| old.id == part.id) {
            Some(old) => plan.conflicts.push(Conflict {
                identical: fs::read(&part.file).ok() == fs::read(&old.file).ok(),
                incoming: part,
                existing: old.clone(),
            }),
            None => plan.new_parts.push(part),
        }
    }
    Ok(plan)
}

/// Runs the import. `resolutions` has one entry per conflict (missing:
/// keep). All new ids are checked before anything is written.
pub fn apply_import(plan: &ImportPlan, resolutions: &[Resolution]) -> Result<ImportReport, Error> {
    let resolution = |index: usize| resolutions.get(index).cloned().unwrap_or_default();
    let mut taken: BTreeSet<String> = scan_library(&plan.target)?
        .parts
        .into_iter()
        .map(|part| part.id)
        .chain(plan.new_parts.iter().map(|part| part.id.clone()))
        .collect();
    for index in 0..plan.conflicts.len() {
        if let Resolution::Rename(id) = resolution(index) {
            validate_part_id(&id)?;
            if !taken.insert(id.clone()) {
                return Err(Error::PartIdTaken { id });
            }
        }
    }
    let mut report = ImportReport::default();
    for part in &plan.new_parts {
        let text = read(&part.file)?;
        let file = free_path(&target_path(plan, &part.file, None));
        write_part(part, &file, &text)?;
        report.added.push(file);
    }
    for (index, conflict) in plan.conflicts.iter().enumerate() {
        match resolution(index) {
            Resolution::Keep => report.kept.push(conflict.existing.id.clone()),
            Resolution::Replace => {
                let text = read(&conflict.incoming.file)?;
                let file = &conflict.existing.file;
                fs::copy(file, backup_path(file)).map_err(|e| import_error(file, &e))?;
                write_part(&conflict.incoming, file, &text)?;
                report.replaced.push(file.clone());
            }
            Resolution::Rename(id) => {
                let text = renamed(&read(&conflict.incoming.file)?, &id).map_err(|reason| {
                    Error::CannotImport {
                        path: conflict.incoming.file.clone(),
                        reason,
                    }
                })?;
                let file = free_path(&target_path(plan, &conflict.incoming.file, Some(&id)));
                write_part(&conflict.incoming, &file, &text)?;
                report.added.push(file);
            }
        }
    }
    Ok(report)
}

fn import_error(path: &Path, error: &std::io::Error) -> Error {
    Error::CannotImport {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

fn read(file: &Path) -> Result<String, Error> {
    fs::read_to_string(file).map_err(|error| import_error(file, &error))
}

/// Same place relative to the target as the file has to the source;
/// `new_id`: file name `<new_id>.toml`.
fn target_path(plan: &ImportPlan, file: &Path, new_id: Option<&str>) -> PathBuf {
    let relative = file.strip_prefix(&plan.source).unwrap_or(file);
    let relative = match file.file_name() {
        Some(name) if relative.is_absolute() => PathBuf::from(name),
        _ => relative.to_path_buf(),
    };
    let path = plan.target.join(relative);
    match new_id {
        Some(id) => path.with_file_name(format!("{id}.toml")),
        None => path,
    }
}

/// `path`, or `<stem>_2.toml`, `<stem>_3.toml`, ... if it exists.
fn free_path(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    (2_u32..)
        .map(|n| path.with_file_name(format!("{stem}_{n}.toml")))
        .find(|candidate| !candidate.exists())
        .unwrap_or_else(|| path.to_path_buf())
}

/// Part text with `[part] id = id`; layout and comments stay.
fn renamed(text: &str, id: &str) -> Result<String, String> {
    let mut doc = text
        .parse::<DocumentMut>()
        .map_err(|error| error.message().to_string())?;
    let Some(part) = doc
        .get_mut("part")
        .and_then(|item| item.as_table_like_mut())
    else {
        return Err("no [part] table".to_string());
    };
    let mut value = toml_edit::Value::from(id);
    if let Some(old) = part.get("id").and_then(toml_edit::Item::as_value) {
        *value.decor_mut() = old.decor().clone();
    }
    part.insert("id", toml_edit::Item::Value(value));
    Ok(doc.to_string())
}

/// Writes the part and copies its data files (curves) that the target does
/// not have yet. Existing data files are never overwritten.
fn write_part(part: &PartInfo, file: &Path, text: &str) -> Result<(), Error> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| import_error(parent, &error))?;
    }
    fs::write(file, text).map_err(|error| import_error(file, &error))?;
    let (Some(from_dir), Some(to_dir)) = (part.file.parent(), file.parent()) else {
        return Ok(());
    };
    let Ok(doc) = text.parse::<toml::Table>() else {
        return Ok(());
    };
    let data = doc
        .get("curves")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|curve| curve.get("file").and_then(toml::Value::as_str));
    for relative in data {
        let relative = Path::new(relative);
        if relative.is_absolute()
            || relative
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            continue;
        }
        let (from, to) = (from_dir.join(relative), to_dir.join(relative));
        if from.is_file() && !to.exists() {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|error| import_error(parent, &error))?;
            }
            fs::copy(&from, &to).map_err(|error| import_error(&from, &error))?;
        }
    }
    Ok(())
}
