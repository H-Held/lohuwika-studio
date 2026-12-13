// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! Live validation: after each change and a quiet time of [`CHECK_DELAY`],
//! check a temporary copy of the part in a background thread. The caller
//! polls; nothing blocks the GUI.

use std::ffi::OsString;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use super::check::{Diagnostic, PartChecker};
use super::part::PartDoc;
use crate::Error;

/// Quiet time after the last change before a check starts.
pub const CHECK_DELAY: Duration = Duration::from_millis(300);

/// Everything a background check needs (no reference to the editor).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckJob {
    pub text: String,
    pub file_name: OsString,
    /// Folder of the part file, for its data files.
    pub base_dir: PathBuf,
    /// Data files relative to the part file (curves).
    pub data_files: Vec<String>,
    /// Lines of each field in `text`.
    pub field_lines: Vec<Range<u32>>,
}

impl CheckJob {
    pub fn of(part: &PartDoc) -> Self {
        let (file_name, base_dir, data_files) = part.check_files();
        Self {
            text: part.text(),
            file_name,
            base_dir,
            data_files,
            field_lines: part.field_lines(),
        }
    }
}

/// Findings of one check, placed at the fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckReport {
    /// One list per field.
    pub fields: Vec<Vec<Diagnostic>>,
    /// Findings outside every field (other parts of the file, no line).
    pub other: Vec<Diagnostic>,
}

/// Puts each finding at the field whose lines contain its line.
pub fn place_diagnostics(diagnostics: Vec<Diagnostic>, lines: &[Range<u32>]) -> CheckReport {
    let mut report = CheckReport {
        fields: vec![Vec::new(); lines.len()],
        other: Vec::new(),
    };
    for diagnostic in diagnostics {
        match lines
            .iter()
            .position(|range| range.contains(&diagnostic.line))
        {
            Some(index) => report.fields[index].push(diagnostic),
            None => report.other.push(diagnostic),
        }
    }
    report
}

/// Debounced background checks of one part.
pub struct LiveCheck {
    checker: Arc<dyn PartChecker>,
    /// When the next check may start.
    due: Option<Instant>,
    running: Option<Receiver<Result<CheckReport, Error>>>,
    result: Option<Result<CheckReport, Error>>,
}

impl LiveCheck {
    pub fn new(checker: Arc<dyn PartChecker>) -> Self {
        Self {
            checker,
            due: None,
            running: None,
            result: None,
        }
    }

    /// The part changed at `now`: check again after [`CHECK_DELAY`]; a newer
    /// change moves the time.
    pub fn changed(&mut self, now: Instant) {
        self.due = Some(now + CHECK_DELAY);
    }

    /// Check at the next poll, without waiting.
    pub fn check_now(&mut self, now: Instant) {
        self.due = Some(now);
    }

    /// A check is waiting or running.
    pub const fn is_busy(&self) -> bool {
        self.due.is_some() || self.running.is_some()
    }

    /// Last finished check; `None` before the first.
    pub const fn result(&self) -> Option<&Result<CheckReport, Error>> {
        self.result.as_ref()
    }

    /// Takes a finished result and starts a due check. `job` is only called
    /// when a check starts. One check runs at a time; changes during a run
    /// start a new check after it.
    pub fn poll(&mut self, now: Instant, job: impl FnOnce() -> CheckJob) {
        if let Some(receiver) = &self.running {
            match receiver.try_recv() {
                Ok(result) => {
                    self.result = Some(result);
                    self.running = None;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.result = Some(Err(Error::LibcheckFailed {
                        reason: "check stopped unexpectedly".to_string(),
                    }));
                    self.running = None;
                }
            }
        }
        if self.due.is_some_and(|due| due <= now) {
            self.due = None;
            let job = job();
            let checker = Arc::clone(&self.checker);
            let (sender, receiver) = mpsc::channel();
            thread::spawn(move || {
                // The receiver may be gone (editor closed); nothing to do then.
                let _ = sender.send(run_job(checker.as_ref(), &job));
            });
            self.running = Some(receiver);
        }
    }

    /// Waits until no check is due or running, at most `limit`. For tests and
    /// tools; the GUI polls instead.
    pub fn wait(&mut self, limit: Duration, job: impl Fn() -> CheckJob) {
        let end = Instant::now() + limit;
        while self.is_busy() && Instant::now() < end {
            self.poll(Instant::now(), &job);
            thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Checks a copy of the part in a new temporary folder, then removes it.
pub fn run_job(checker: &dyn PartChecker, job: &CheckJob) -> Result<CheckReport, Error> {
    let dir = TempDir::new().map_err(|error| Error::LibcheckFailed {
        reason: format!("cannot make a temporary copy: {error}"),
    })?;
    let file = dir.path.join(&job.file_name);
    fs::write(&file, &job.text).map_err(|error| Error::LibcheckFailed {
        reason: format!("cannot make a temporary copy: {error}"),
    })?;
    for data in &job.data_files {
        let relative = Path::new(data);
        // Only plain relative paths; libcheck reports the others itself.
        if relative.is_absolute()
            || relative
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir))
        {
            continue;
        }
        let target = dir.path.join(relative);
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        // A missing data file is reported by libcheck, as for the original.
        let _ = fs::copy(job.base_dir.join(relative), target);
    }
    let diagnostics = checker.check(&file)?;
    Ok(place_diagnostics(diagnostics, &job.field_lines))
}

/// Temporary folder, removed on drop.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "mspice-studio-check-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        if path.exists() {
            fs::remove_dir_all(&path)?;
        }
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
