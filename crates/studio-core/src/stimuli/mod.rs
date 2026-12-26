// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Device and stimulus editor (studio#020): `[[devices]]` with their
//! `stimulus`, `[[sweep]]` and `[tolerance]` of the project file
//! `<name>.lohuwika.toml`. LoHuWiKa owns the format (LoHuWiKa#335,
//! `docs/api/project.md`, format 1.0) and checks it with
//! `lohuwika check-project`; Studio only reads and writes the TOML document.

mod check;
mod doc;
mod mode;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

pub use check::{
    CHECK_COPY_PREFIX, CHECK_PROJECT_COMMAND, CheckedText, CliProjectChecker, OWNED_SECTIONS,
    PROJECT_CHECK_DELAY, PROJECT_CHECK_MAJOR, Problem, ProjectCheck, ProjectChecker, UNKNOWN_KEY,
    check_project_args, parse_check_json,
};
pub use doc::{
    DEVICE_KEYS, Device, ProjectDoc, Sweep, SweepKind, TolItem, TolTarget, Tolerance, typed_value,
    value_text,
};
pub use mode::{
    Mode, NO_PREVIEW_VALUE, Preview, PreviewContext, RANDOM_NOTE, StimulusForm, preview,
};

use crate::library::{LIBRARY_MANIFEST, PartInfo, find_installed_library, scan_library};
use crate::{Error, tests_file};

/// One `[[drives]]` entry of a part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartDrive {
    pub name: String,
    pub unit: String,
    /// `default` when it is a plain number.
    pub default: Option<f64>,
}

/// Drives of the part file `file`, in file order. Unreadable: none.
pub fn part_drives(file: &Path) -> Vec<PartDrive> {
    let Ok(text) = fs::read_to_string(file) else {
        return Vec::new();
    };
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let Some(drives) = table.get("drives").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    drives
        .iter()
        .filter_map(|drive| {
            let text = |key: &str| drive.get(key).and_then(toml::Value::as_str);
            Some(PartDrive {
                name: text("name")?.to_string(),
                unit: text("unit").unwrap_or_default().to_string(),
                default: drive.get("default").and_then(|value| {
                    value
                        .as_float()
                        .or_else(|| value.as_integer().map(|n| n as f64))
                }),
            })
        })
        .collect()
}

/// Part libraries for the check and the part list: the LoHuWiKa library
/// next to the programs, and the project folder `libraries/` when it holds a
/// `library.toml`.
/// Used by the stimulus editor (studio#020) and the test runner (studio#046).
pub fn project_libraries(project_dir: &Path, lohuwika_path: Option<&Path>) -> Vec<PathBuf> {
    project_libraries_with(
        project_dir,
        lohuwika_path,
        crate::engine_env().as_deref(),
        std::env::var_os("PATH").as_deref(),
    )
}

/// As [`project_libraries`] with given values of `LOHUWIKA_BIN` and `PATH`.
pub fn project_libraries_with(
    project_dir: &Path,
    lohuwika_path: Option<&Path>,
    env: Option<&std::ffi::OsStr>,
    path_var: Option<&std::ffi::OsStr>,
) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = find_installed_library(lohuwika_path, env, path_var)
        .into_iter()
        .collect();
    let own = project_dir.join("libraries");
    if own.join(LIBRARY_MANIFEST).is_file() {
        out.push(own);
    }
    out
}

/// The editor of one project: file, document, check, pending removal.
pub struct StimulusEditor {
    checker: Arc<dyn ProjectChecker>,
    project_dir: Option<PathBuf>,
    doc: Option<ProjectDoc>,
    /// Why there is no document (`STU200`, `STU201`, `STU207`), or the last
    /// save error.
    error: Option<Error>,
    check: ProjectCheck,
    libraries: Vec<PathBuf>,
    parts: Vec<PartInfo>,
    /// Device waiting for the confirmation of its removal.
    pending_remove: Option<usize>,
}

impl StimulusEditor {
    pub fn new(checker: Arc<dyn ProjectChecker>) -> Self {
        Self {
            check: ProjectCheck::new(Arc::clone(&checker)),
            checker,
            project_dir: None,
            doc: None,
            error: None,
            libraries: Vec::new(),
            parts: Vec::new(),
            pending_remove: None,
        }
    }

    /// Reads the project file of `project_dir` with `libraries`; starts a
    /// check. Without a file, or with a broken one, the editor is read-only
    /// and [`Self::error`] says why.
    pub fn load(&mut self, project_dir: Option<&Path>, libraries: Vec<PathBuf>) {
        self.project_dir = project_dir.map(Path::to_path_buf);
        self.check = ProjectCheck::new(Arc::clone(&self.checker));
        self.pending_remove = None;
        self.doc = None;
        self.error = None;
        self.parts = libraries
            .iter()
            .filter_map(|dir| scan_library(dir).ok())
            .flat_map(|library| library.parts)
            .collect();
        self.parts.sort_by(|a, b| a.id.cmp(&b.id));
        self.parts.dedup_by(|a, b| a.id == b.id);
        self.libraries = libraries;
        let Some(dir) = project_dir else {
            return;
        };
        let file = match tests_file(dir) {
            Ok(Some(file)) => file,
            Ok(None) => {
                self.error = Some(Error::NoProjectFile {
                    dir: dir.to_path_buf(),
                });
                return;
            }
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        match ProjectDoc::open(&file) {
            Ok(doc) => {
                self.doc = Some(doc);
                self.check.check_now(Instant::now());
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Reads the file again; unsaved edits are lost.
    pub fn reload(&mut self) {
        let dir = self.project_dir.clone();
        let libraries = self.libraries.clone();
        self.load(dir.as_deref(), libraries);
    }

    pub fn project_dir(&self) -> Option<&Path> {
        self.project_dir.as_deref()
    }

    pub const fn doc(&self) -> Option<&ProjectDoc> {
        self.doc.as_ref()
    }

    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    pub fn libraries(&self) -> &[PathBuf] {
        &self.libraries
    }

    /// Parts of the libraries, sorted by id.
    pub fn parts(&self) -> &[PartInfo] {
        &self.parts
    }

    pub fn part(&self, id: &str) -> Option<&PartInfo> {
        self.parts.iter().find(|part| part.id == id)
    }

    /// Drives of the part `id`.
    pub fn drives(&self, id: &str) -> Vec<PartDrive> {
        self.part(id)
            .map(|part| part_drives(&part.file))
            .unwrap_or_default()
    }

    /// Where previews find their files; `drive` of device `index` gives the
    /// default before the first step.
    pub fn preview_context(&self, index: usize, drive: &str) -> PreviewContext {
        let default = self
            .doc
            .as_ref()
            .and_then(|doc| doc.devices().into_iter().nth(index))
            .and_then(|device| {
                self.drives(&device.part)
                    .into_iter()
                    .find(|d| d.name == drive)
            })
            .and_then(|d| d.default);
        PreviewContext {
            project_dir: self
                .doc
                .as_ref()
                .and_then(|doc| doc.file().parent())
                .map(Path::to_path_buf)
                .unwrap_or_default(),
            libraries: self.libraries.clone(),
            default,
        }
    }

    /// Changes the document with `change` at `now` and checks it again.
    /// Read-only (no document): nothing happens.
    pub fn edit(&mut self, now: Instant, change: impl FnOnce(&mut ProjectDoc)) {
        if let Some(doc) = &mut self.doc {
            let before = doc.text();
            change(doc);
            if doc.text() != before {
                self.check.changed(now);
            }
        }
    }

    /// As [`Self::edit`] for a change that can fail (`STU206`).
    pub fn try_edit(
        &mut self,
        now: Instant,
        change: impl FnOnce(&mut ProjectDoc) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut outcome = Ok(());
        self.edit(now, |doc| outcome = change(doc));
        outcome
    }

    /// Takes a finished check and starts a due one. Once per frame.
    pub fn poll(&mut self, now: Instant) {
        if let Some(doc) = &self.doc {
            self.check
                .poll(now, doc.file(), &doc.text(), &self.libraries);
        }
    }

    pub const fn is_checking(&self) -> bool {
        self.check.is_busy()
    }

    /// Waits for the check, at most `limit`. For tests.
    pub fn wait_for_check(&mut self, limit: std::time::Duration) {
        if let Some(doc) = &self.doc {
            let (file, text) = (doc.file().to_path_buf(), doc.text());
            self.check.wait(limit, &file, &text, &self.libraries);
        }
    }

    /// Result of the check of the current text; `None` while it is pending.
    pub fn current_check(&self) -> Option<&Result<Vec<Problem>, Error>> {
        let doc = self.doc.as_ref()?;
        let result = self.check.result()?;
        (result.text == doc.text() && !self.check.is_busy()).then_some(&result.outcome)
    }

    /// Problems of the current check, or of the last one while a new one runs.
    pub fn problems(&self) -> &[Problem] {
        match self.check.result().map(|r| &r.outcome) {
            Some(Ok(problems)) => problems,
            _ => &[],
        }
    }

    /// Problems at `key` or inside it.
    pub fn problems_at(&self, key: &str) -> Vec<&Problem> {
        self.problems().iter().filter(|p| p.is_in(key)).collect()
    }

    /// Problems outside the sections the editor writes, and unknown keys.
    pub fn other_problems(&self) -> Vec<&Problem> {
        self.problems()
            .iter()
            .filter(|p| !p.blocks_save())
            .collect()
    }

    /// Why saving is not possible now; `None`: it is.
    pub fn save_blocker(&self) -> Option<String> {
        let Some(doc) = &self.doc else {
            return Some("read-only".to_string());
        };
        if !doc.is_modified() {
            return Some("no changes".to_string());
        }
        match self.current_check() {
            None => Some("checking".to_string()),
            Some(Err(error)) => Some(format!("{}: {error}", error.code())),
            Some(Ok(problems)) => {
                let count = problems.iter().filter(|p| p.blocks_save()).count();
                match count {
                    0 => None,
                    1 => Some("1 field error".to_string()),
                    n => Some(format!("{n} field errors")),
                }
            }
        }
    }

    pub fn can_save(&self) -> bool {
        self.save_blocker().is_none()
    }

    /// Saves when [`Self::can_save`]; a save error is kept in
    /// [`Self::error`] and the document stays.
    pub fn save(&mut self) -> Result<(), Error> {
        if let Some(reason) = self.save_blocker() {
            return Err(Error::CannotSaveProjectFile {
                path: self
                    .doc
                    .as_ref()
                    .map(|d| d.file().to_path_buf())
                    .unwrap_or_default(),
                reason,
            });
        }
        let outcome = self.doc.as_mut().map_or(Ok(()), ProjectDoc::save);
        self.error = outcome.as_ref().err().cloned();
        outcome
    }

    /// Asks for the removal of device `index`; [`Self::confirm_remove`] or
    /// [`Self::cancel_remove`] answers.
    pub fn request_remove(&mut self, index: usize) {
        self.pending_remove = Some(index);
    }

    pub const fn pending_remove(&self) -> Option<usize> {
        self.pending_remove
    }

    pub fn confirm_remove(&mut self, now: Instant) {
        if let Some(index) = self.pending_remove.take() {
            self.edit(now, |doc| doc.remove_device(index));
        }
    }

    pub const fn cancel_remove(&mut self) {
        self.pending_remove = None;
    }
}
