// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Validation of the project file by `lohuwika check-project --json`
//! (LoHuWiKa#335, `docs/api/project.md`). Studio has no rules of its own: it
//! places the problems at the fields by their `key`.
//!
//! The check reads a copy of the edited text next to the project file, so the
//! netlist, the KiCad netlist and the stimulus files resolve as for the file
//! itself. The copy is named `.studio-check-<process>-<n>.lohuwika.toml`
//! and removed after the check.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::Error;
use crate::project_tests::error_line;
use crate::run::{engine_env, find_engine};

/// Command of `lohuwika` that checks a project file.
pub const CHECK_PROJECT_COMMAND: &str = "check-project";

/// MAJOR of `project_check_version` that Studio reads.
pub const PROJECT_CHECK_MAJOR: &str = "1";

/// Start of the name of the temporary check copy. Other parts of Studio skip
/// these files when they look for the project file.
pub const CHECK_COPY_PREFIX: &str = ".studio-check-";

/// Quiet time after the last change before a check starts.
pub const PROJECT_CHECK_DELAY: Duration = Duration::from_millis(300);

/// Sections of the project file that the editor writes. Problems there
/// (other than unknown keys) block saving.
pub const OWNED_SECTIONS: [&str; 3] = ["devices", "sweep", "tolerance"];

/// Code of an unknown key. Studio keeps unknown keys (R4), so they never
/// block saving.
pub const UNKNOWN_KEY: &str = "E1500";

/// One problem of `check-project`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub code: String,
    pub message: String,
    /// Line in the project file; 0: none.
    pub line: u32,
    /// Key path, e.g. `devices[0].nodes.p`; empty: none.
    pub key: String,
}

impl Problem {
    /// `E1534: <message>`, as shown in the editor.
    pub fn text(&self) -> String {
        format!("{}: {}", self.code, self.message)
    }

    /// The problem is at `key` or inside it (`devices[0]` holds
    /// `devices[0].nodes.p`).
    pub fn is_in(&self, key: &str) -> bool {
        self.key
            .strip_prefix(key)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
    }

    /// The problem is in a section the editor writes and is no unknown key:
    /// saving waits until it is fixed.
    pub fn blocks_save(&self) -> bool {
        self.code != UNKNOWN_KEY && OWNED_SECTIONS.iter().any(|section| self.is_in(section))
    }
}

/// Reads the JSON answer of `lohuwika check-project --json`.
pub fn parse_check_json(text: &str) -> Result<Vec<Problem>, Error> {
    let failed = |reason: String| Error::ProjectCheckFailed { reason };
    let value: Value = serde_json::from_str(text.trim())
        .map_err(|error| failed(format!("unreadable answer: {error}")))?;
    let version = value
        .get("project_check_version")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if version.split('.').next() != Some(PROJECT_CHECK_MAJOR) {
        return Err(Error::ProjectCheckVersion {
            version: version.to_string(),
        });
    }
    let list = value
        .get("errors")
        .and_then(Value::as_array)
        .ok_or_else(|| failed("unreadable answer: no errors list".to_string()))?;
    let text_of = |item: &Value, key: &str| {
        item.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Ok(list
        .iter()
        .map(|item| Problem {
            code: text_of(item, "code"),
            message: text_of(item, "message"),
            line: item
                .get("line")
                .and_then(Value::as_u64)
                .and_then(|line| u32::try_from(line).ok())
                .unwrap_or(0),
            key: text_of(item, "key"),
        })
        .collect())
}

/// Arguments of `lohuwika` for a check of `file` with `libraries`.
pub fn check_project_args(file: &Path, libraries: &[PathBuf]) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![CHECK_PROJECT_COMMAND.into(), file.into()];
    for library in libraries {
        args.push("--library".into());
        args.push(library.into());
    }
    args.push("--json".into());
    args
}

/// Checks one project file. The GUI uses [`CliProjectChecker`], tests a fake.
pub trait ProjectChecker: Send + Sync {
    fn check(&self, file: &Path, libraries: &[PathBuf]) -> Result<Vec<Problem>, Error>;
}

/// Runs the real `lohuwika check-project`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliProjectChecker {
    /// `lohuwika_path` setting; else `LOHUWIKA_BIN`, else `PATH`.
    setting: Option<PathBuf>,
}

impl CliProjectChecker {
    pub const fn new(setting: Option<PathBuf>) -> Self {
        Self { setting }
    }
}

impl ProjectChecker for CliProjectChecker {
    fn check(&self, file: &Path, libraries: &[PathBuf]) -> Result<Vec<Problem>, Error> {
        let program = find_engine(
            self.setting.as_deref(),
            engine_env().as_deref(),
            std::env::var_os("PATH").as_deref(),
        )?;
        let output = Command::new(&program)
            .args(check_project_args(file, libraries))
            .stdin(Stdio::null())
            .output()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => Error::EngineNotFound {
                    program: program.display().to_string(),
                },
                _ => Error::ProjectCheckFailed {
                    reason: format!("cannot start '{}': {error}", program.display()),
                },
            })?;
        // Exit 0: clean, 1: problems; both write the answer.
        match output.status.code() {
            Some(0 | 1) => parse_check_json(&String::from_utf8_lossy(&output.stdout)),
            code => {
                let stderr = error_line(&String::from_utf8_lossy(&output.stderr));
                let status = code.map_or_else(
                    || "ended without exit code".to_string(),
                    |code| format!("exit code {code}"),
                );
                Err(Error::ProjectCheckFailed {
                    reason: if stderr.is_empty() {
                        status
                    } else {
                        format!("{status}: {stderr}")
                    },
                })
            }
        }
    }
}

/// Result of one check: the text it checked and the problems.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedText {
    pub text: String,
    pub outcome: Result<Vec<Problem>, Error>,
}

/// Debounced background checks of the edited project file.
pub struct ProjectCheck {
    checker: Arc<dyn ProjectChecker>,
    due: Option<Instant>,
    /// The running check and the text it checks.
    running: Option<(Receiver<CheckedText>, String)>,
    result: Option<CheckedText>,
}

impl ProjectCheck {
    pub fn new(checker: Arc<dyn ProjectChecker>) -> Self {
        Self {
            checker,
            due: None,
            running: None,
            result: None,
        }
    }

    /// The text changed at `now`: check after [`PROJECT_CHECK_DELAY`].
    pub fn changed(&mut self, now: Instant) {
        self.due = Some(now + PROJECT_CHECK_DELAY);
    }

    /// Check at the next poll.
    pub fn check_now(&mut self, now: Instant) {
        self.due = Some(now);
    }

    pub const fn is_busy(&self) -> bool {
        self.due.is_some() || self.running.is_some()
    }

    /// Last finished check.
    pub const fn result(&self) -> Option<&CheckedText> {
        self.result.as_ref()
    }

    /// Takes a finished result and starts a due check of `text`, a copy of
    /// `file` with `libraries`.
    pub fn poll(&mut self, now: Instant, file: &Path, text: &str, libraries: &[PathBuf]) {
        if let Some((receiver, checked)) = &mut self.running {
            match receiver.try_recv() {
                Ok(result) => {
                    self.result = Some(result);
                    self.running = None;
                }
                Err(TryRecvError::Empty) => return,
                // The thread ended without a result (the checker panicked):
                // STU202 for the text it checked, so it is shown (studio#051).
                Err(TryRecvError::Disconnected) => {
                    self.result = Some(CheckedText {
                        text: std::mem::take(checked),
                        outcome: Err(Error::ProjectCheckFailed {
                            reason: "check stopped unexpectedly".to_string(),
                        }),
                    });
                    self.running = None;
                }
            }
        }
        if self.due.is_some_and(|due| due <= now) {
            self.due = None;
            let checker = Arc::clone(&self.checker);
            let file = file.to_path_buf();
            let text = text.to_string();
            let libraries = libraries.to_vec();
            let (sender, receiver) = mpsc::channel();
            self.running = Some((receiver, text.clone()));
            thread::spawn(move || {
                let outcome = check_copy(checker.as_ref(), &file, &text, &libraries);
                // The receiver may be gone (panel closed); nothing to do then.
                let _ = sender.send(CheckedText { text, outcome });
            });
        }
    }

    /// Waits until no check is due or running, at most `limit`. For tests.
    pub fn wait(&mut self, limit: Duration, file: &Path, text: &str, libraries: &[PathBuf]) {
        let end = Instant::now() + limit;
        while self.is_busy() && Instant::now() < end {
            self.poll(Instant::now(), file, text, libraries);
            thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Removes the check copy when dropped, also when the checker panics
/// (studio#051).
struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Writes `text` as a hidden copy next to `file`, checks it, removes it.
fn check_copy(
    checker: &dyn ProjectChecker,
    file: &Path,
    text: &str,
    libraries: &[PathBuf],
) -> Result<Vec<Problem>, Error> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = file.parent().unwrap_or_else(|| Path::new("."));
    let copy = dir.join(format!(
        "{CHECK_COPY_PREFIX}{}-{}{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        crate::TESTS_FILE_SUFFIX
    ));
    fs::write(&copy, text).map_err(|error| Error::ProjectCheckFailed {
        reason: format!("cannot write '{}': {error}", copy.display()),
    })?;
    let copy = RemoveOnDrop(copy);
    checker.check(&copy.0, libraries)
}
