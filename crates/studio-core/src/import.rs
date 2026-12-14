// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Import buttons (studio#003): copy KiCad files, libraries and simulation
//! cases into the project folders.
//!
//! Safety rules: the source is only read, never moved, changed or deleted.
//! The copy has the same bytes. An existing file in the project is never
//! overwritten: the copy gets ` (2)`, ` (3)` ... before the extension.
//! Symbolic links are copied as files (their content).

use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::kicad_sexpr::{KicadKind, read_kicad};
use crate::{Error, LIBRARY_MANIFEST};

/// Largest file (and largest library folder) that is imported.
pub const IMPORT_LIMIT: u64 = 256 * 1024 * 1024;

/// Shown at KiCad files in the project tree.
pub const KICAD_NOTE: &str = "KiCad files are stored only. Running needs a netlist case.";

/// Tooltip of the disabled import buttons.
pub const IMPORT_NEEDS_PROJECT: &str = "Open or create a project first";

/// Deepest folder level copied from a library folder. Guards against loops
/// through linked folders.
const MAX_DEPTH: usize = 32;

/// Highest number tried for a free name, `name (9999).ext`.
const MAX_COPY_NUMBER: u32 = 9999;

/// Asks the user for files. The GUI uses a native dialog, tests a fixed list.
pub trait FileChooser {
    /// Chosen files; empty: the user cancelled. `extensions` (lowercase,
    /// without dot) may be used as filter.
    fn pick_files(&mut self, title: &str, extensions: &[&str]) -> Vec<PathBuf>;
}

/// The three import buttons. The button decides the target folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportButton {
    Kicad,
    Library,
    Case,
}

impl ImportButton {
    pub const ALL: [Self; 3] = [Self::Kicad, Self::Library, Self::Case];

    /// Text of the button.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Kicad => "Import KiCad files",
            Self::Library => "Import library",
            Self::Case => "Import simulation case",
        }
    }

    /// Title of the file dialog.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Kicad => "Choose KiCad files to import",
            Self::Library => "Choose library files (library.toml, .lib, .sub, .mod, .cir)",
            Self::Case => "Choose simulation cases to import",
        }
    }

    /// Extensions offered in the file dialog.
    pub const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Kicad => &["kicad_sch", "kicad_pcb", "kicad_pro"],
            Self::Library => &["toml", "lib", "sub", "mod", "cir"],
            Self::Case => &["cir", "sp", "net", "spice", "toml"],
        }
    }

    /// Project folder the files land in.
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Kicad => "kicad",
            Self::Library => "libraries",
            Self::Case => "cases",
        }
    }
}

impl fmt::Display for ImportButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Kicad => "KiCad",
            Self::Library => "library",
            Self::Case => "simulation case",
        })
    }
}

/// What a file is, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Kicad(KicadKind),
    /// `library.toml`, or a folder with one: the whole folder is copied.
    LibraryFolder,
    /// `.lib`, `.sub`, `.mod`, `.cir` through the library button.
    SpiceLibrary,
    /// `.cir`, `.sp`, `.net`, `.spice` through the case button.
    SpiceCase,
    /// `*.lohuwika.toml` through the case button.
    LoHuWiKaCase,
}

impl FileKind {
    /// Project folder of this kind.
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Kicad(_) => "kicad",
            Self::LibraryFolder | Self::SpiceLibrary => "libraries",
            Self::SpiceCase | Self::LoHuWiKaCase => "cases",
        }
    }
}

impl fmt::Display for FileKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kicad(kind) => kind.fmt(f),
            Self::LibraryFolder => f.write_str("LoHuWiKa library"),
            Self::SpiceLibrary => f.write_str("SPICE library"),
            Self::SpiceCase => f.write_str("SPICE netlist"),
            Self::LoHuWiKaCase => f.write_str("LoHuWiKa case"),
        }
    }
}

/// Decides if `path` is accepted by `button`, by its extension (case
/// insensitive). Reads the disk only to see if `path` is a folder.
pub fn classify(path: &Path, button: ImportButton) -> Result<FileKind, Error> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let kind = match button {
        ImportButton::Kicad => match extension.as_str() {
            "kicad_sch" => Some(FileKind::Kicad(KicadKind::Schematic)),
            "kicad_pcb" => Some(FileKind::Kicad(KicadKind::Pcb)),
            "kicad_pro" => Some(FileKind::Kicad(KicadKind::Project)),
            _ => None,
        },
        ImportButton::Library => {
            if name == LIBRARY_MANIFEST {
                Some(FileKind::LibraryFolder)
            } else if path.is_dir() {
                if path.join(LIBRARY_MANIFEST).is_file() {
                    Some(FileKind::LibraryFolder)
                } else {
                    return Err(Error::ImportInvalid {
                        path: path.to_path_buf(),
                        kind: FileKind::LibraryFolder.to_string(),
                        reason: "folder has no library.toml".to_string(),
                    });
                }
            } else if matches!(extension.as_str(), "lib" | "sub" | "mod" | "cir") {
                Some(FileKind::SpiceLibrary)
            } else {
                None
            }
        }
        ImportButton::Case => {
            if name.ends_with(".lohuwika.toml") || name.ends_with(OLD_CASE_SUFFIX) {
                Some(FileKind::LoHuWiKaCase)
            } else if matches!(extension.as_str(), "cir" | "sp" | "net" | "spice") {
                Some(FileKind::SpiceCase)
            } else {
                None
            }
        }
    };
    kind.ok_or_else(|| Error::ImportUnsupported {
        path: path.to_path_buf(),
        extension: path
            .extension()
            .map(|extension| extension.to_string_lossy().into_owned())
            .unwrap_or_default(),
        button: button.to_string(),
    })
}

/// Result of one chosen file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportResult {
    pub source: PathBuf,
    pub outcome: Result<Imported, Error>,
}

/// Where an imported file (or library folder) landed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imported {
    pub kind: FileKind,
    pub target: PathBuf,
    /// The name was taken; `target` has ` (n)` added.
    pub renamed: bool,
}

impl ImportResult {
    /// `<file>: imported`, `<file>: renamed to <name>` or
    /// `<file>: rejected: error <code>: <text>`.
    pub fn line(&self) -> String {
        let file = self
            .source
            .file_name()
            .unwrap_or(self.source.as_os_str())
            .to_string_lossy();
        match &self.outcome {
            Ok(imported) if imported.renamed => {
                let name = imported
                    .target
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();
                format!("{file}: renamed to {name}")
            }
            Ok(_) => format!("{file}: imported"),
            Err(error) => format!("{file}: rejected: error {}: {error}", error.code()),
        }
    }
}

/// Imports each file of `paths` through `button` into `project_dir`. One bad
/// file does not stop the others.
pub fn import_files(
    project_dir: &Path,
    button: ImportButton,
    paths: &[PathBuf],
) -> Vec<ImportResult> {
    paths
        .iter()
        .map(|path| ImportResult {
            source: path.clone(),
            outcome: import_one(project_dir, button, path),
        })
        .collect()
}

fn import_one(project_dir: &Path, button: ImportButton, path: &Path) -> Result<Imported, Error> {
    let kind = classify(path, button)?;
    let target_dir = project_dir.join(kind.folder());
    if kind == FileKind::LibraryFolder {
        let source = if path.is_dir() {
            path
        } else {
            // The chosen `library.toml` must exist, or nothing is copied.
            fs::metadata(path).map_err(|error| unreadable(path, &error))?;
            path.parent().unwrap_or(path)
        };
        return import_folder(project_dir, &target_dir, source);
    }
    let bytes = read_limited(path)?;
    check(kind, path, &bytes)?;
    let name = path.file_name().unwrap_or(path.as_os_str());
    fs::create_dir_all(&target_dir).map_err(|error| Error::cannot_write(&target_dir, &error))?;
    let (target, renamed) = write_new(&target_dir, &name.to_string_lossy(), &bytes)?;
    Ok(Imported {
        kind,
        target,
        renamed,
    })
}

/// Content check of one file, before anything is written.
fn check(kind: FileKind, path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let invalid = |reason: String| Error::ImportInvalid {
        path: path.to_path_buf(),
        kind: kind.to_string(),
        reason,
    };
    match kind {
        FileKind::Kicad(kicad) => read_kicad(kicad, bytes).map(drop).map_err(invalid),
        _ if bytes.is_empty() => Err(invalid("file is empty".to_string())),
        FileKind::LoHuWiKaCase => {
            let text = std::str::from_utf8(bytes).map_err(|_| invalid("not text".to_string()))?;
            text.parse::<toml::Table>()
                .map(drop)
                .map_err(|error| invalid(error.message().trim_end().to_string()))
        }
        // SPICE syntax is checked by LoHuWiKa when the case runs.
        FileKind::SpiceLibrary | FileKind::SpiceCase | FileKind::LibraryFolder => Ok(()),
    }
}

fn unreadable(path: &Path, error: &io::Error) -> Error {
    Error::ImportUnreadable {
        path: path.to_path_buf(),
        reason: error.to_string(),
    }
}

/// Reads a regular file (links followed), at most `IMPORT_LIMIT` bytes.
fn read_limited(path: &Path) -> Result<Vec<u8>, Error> {
    let metadata = fs::metadata(path).map_err(|error| unreadable(path, &error))?;
    if !metadata.is_file() {
        return Err(Error::ImportUnreadable {
            path: path.to_path_buf(),
            reason: "not a regular file".to_string(),
        });
    }
    if metadata.len() > IMPORT_LIMIT {
        return Err(Error::ImportTooLarge {
            path: path.to_path_buf(),
        });
    }
    let file = fs::File::open(path).map_err(|error| unreadable(path, &error))?;
    let mut bytes = Vec::new();
    file.take(IMPORT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| unreadable(path, &error))?;
    // The file grew after the size check.
    if bytes.len() as u64 > IMPORT_LIMIT {
        return Err(Error::ImportTooLarge {
            path: path.to_path_buf(),
        });
    }
    Ok(bytes)
}

/// Old case file suffix, still accepted by the case button.
const OLD_CASE_SUFFIX: &str = ".mspice.toml"; // alter-name-fallback

/// `name` split into stem and extension. `x.lohuwika.toml` keeps
/// `.lohuwika.toml` as extension; `.hidden` has no extension.
fn split_name(name: &str) -> (&str, &str) {
    let lower = name.to_lowercase();
    if lower.len() == name.len()
        && lower.ends_with(".lohuwika.toml")
        && name.len() > ".lohuwika.toml".len()
    {
        return name.split_at(name.len() - ".lohuwika.toml".len());
    }
    if lower.len() == name.len()
        && lower.ends_with(OLD_CASE_SUFFIX)
        && name.len() > OLD_CASE_SUFFIX.len()
    {
        return name.split_at(name.len() - OLD_CASE_SUFFIX.len());
    }
    match name.rfind('.') {
        Some(index) if index > 0 => name.split_at(index),
        _ => (name, ""),
    }
}

/// Candidate names: `name`, `stem (2)ext`, `stem (3)ext`, ...
fn candidates(name: &str) -> impl Iterator<Item = (String, bool)> + '_ {
    let (stem, extension) = split_name(name);
    std::iter::once((name.to_string(), false)).chain(
        (2..=MAX_COPY_NUMBER).map(move |number| (format!("{stem} ({number}){extension}"), true)),
    )
}

/// Writes `bytes` to the first free name in `dir`. Never overwrites: the
/// file is made with `create_new`.
fn write_new(dir: &Path, name: &str, bytes: &[u8]) -> Result<(PathBuf, bool), Error> {
    for (candidate, renamed) in candidates(name) {
        let target = dir.join(&candidate);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
        {
            Ok(mut file) => {
                if let Err(error) = file.write_all(bytes).and_then(|()| file.flush()) {
                    drop(file);
                    // Only our own new file is removed.
                    let _ = fs::remove_file(&target);
                    return Err(Error::cannot_write(&target, &error));
                }
                return Ok((target, renamed));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(Error::cannot_write(&target, &error)),
        }
    }
    Err(no_free_name(dir, name))
}

fn no_free_name(dir: &Path, name: &str) -> Error {
    Error::CannotWrite {
        path: dir.join(name),
        reason: format!("no free name up to ({MAX_COPY_NUMBER})"),
    }
}

/// Copies the library folder `source` into `target_dir`.
fn import_folder(project_dir: &Path, target_dir: &Path, source: &Path) -> Result<Imported, Error> {
    let invalid = |reason: &str| Error::ImportInvalid {
        path: source.to_path_buf(),
        kind: FileKind::LibraryFolder.to_string(),
        reason: reason.to_string(),
    };
    let name = source
        .canonicalize()
        .map_err(|error| unreadable(source, &error))?
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| invalid("folder has no name"))?;
    // Copying a folder into itself would never end.
    if let (Ok(project), Ok(from)) = (project_dir.canonicalize(), source.canonicalize())
        && project.starts_with(&from)
    {
        return Err(invalid("folder contains the project"));
    }
    let mut files = Vec::new();
    let mut total = 0_u64;
    collect(source, Path::new(""), 0, &mut files, &mut total, &invalid)?;
    fs::create_dir_all(target_dir).map_err(|error| Error::cannot_write(target_dir, &error))?;
    for (candidate, renamed) in candidates(&name) {
        let target = target_dir.join(&candidate);
        match fs::create_dir(&target) {
            Ok(()) => {
                return match copy_files(source, &target, &files) {
                    Ok(()) => Ok(Imported {
                        kind: FileKind::LibraryFolder,
                        target,
                        renamed,
                    }),
                    Err(error) => {
                        // Only the folder this call made is removed.
                        let _ = fs::remove_dir_all(&target);
                        Err(error)
                    }
                };
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(Error::cannot_write(&target, &error)),
        }
    }
    Err(no_free_name(target_dir, &name))
}

/// Relative paths of all regular files below `dir` (links followed) and their
/// total size. Other entries (sockets, devices) are left out.
fn collect(
    root: &Path,
    relative: &Path,
    depth: usize,
    files: &mut Vec<PathBuf>,
    total: &mut u64,
    invalid: &dyn Fn(&str) -> Error,
) -> Result<(), Error> {
    if depth > MAX_DEPTH {
        return Err(invalid("folders nested too deep"));
    }
    let dir = root.join(relative);
    let entries = fs::read_dir(&dir).map_err(|error| unreadable(&dir, &error))?;
    let mut names = Vec::new();
    for entry in entries {
        names.push(entry.map_err(|error| unreadable(&dir, &error))?.file_name());
    }
    names.sort();
    for name in names {
        let path = dir.join(&name);
        let metadata = fs::metadata(&path).map_err(|error| unreadable(&path, &error))?;
        if metadata.is_dir() {
            collect(
                root,
                &relative.join(&name),
                depth + 1,
                files,
                total,
                invalid,
            )?;
        } else if metadata.is_file() {
            *total += metadata.len();
            if *total > IMPORT_LIMIT {
                return Err(Error::ImportTooLarge {
                    path: root.to_path_buf(),
                });
            }
            files.push(relative.join(&name));
        }
    }
    Ok(())
}

fn copy_files(source: &Path, target: &Path, files: &[PathBuf]) -> Result<(), Error> {
    for relative in files {
        let bytes = read_limited(&source.join(relative))?;
        let to = target.join(relative);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|error| Error::cannot_write(parent, &error))?;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&to)
            .map_err(|error| Error::cannot_write(&to, &error))?;
        file.write_all(&bytes)
            .map_err(|error| Error::cannot_write(&to, &error))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::split_name;

    #[test]
    fn split_names() {
        assert_eq!(split_name("a.kicad_sch"), ("a", ".kicad_sch"));
        assert_eq!(split_name("amp.lohuwika.toml"), ("amp", ".lohuwika.toml"));
        assert_eq!(split_name("AMP.LOHUWIKA.TOML"), ("AMP", ".LOHUWIKA.TOML"));
        assert_eq!(split_name(".lohuwika.toml"), (".lohuwika", ".toml"));
        assert_eq!(split_name("amp.mspice.toml"), ("amp", ".mspice.toml")); // alter-name-fallback
        assert_eq!(split_name("lib"), ("lib", ""));
        assert_eq!(split_name(".hidden"), (".hidden", ""));
    }
}
