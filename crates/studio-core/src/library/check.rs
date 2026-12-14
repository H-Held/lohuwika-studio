// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Runs `lohuwika-libcheck check --format=json` and reads its report.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{exe_name, lohuwika_dirs};
use crate::Error;

/// Validator program of LoHuWiKa.
pub const LIBCHECK_PROGRAM: &str = "lohuwika-libcheck";

/// Old name of the validator program, searched after [`LIBCHECK_PROGRAM`].
pub const LIBCHECK_PROGRAM_OLD: &str = "mspice-libcheck"; // alter-name-fallback

/// Environment variable with the `lohuwika` program (or its folder); same as
/// [`crate::ENGINE_ENV`].
pub const LOHUWIKA_BIN_ENV: &str = crate::ENGINE_ENV;

/// Report schema this Studio reads.
const SCHEMA: &str = "lohuwika-libcheck-diagnostics/1";

/// One finding of `lohuwika-libcheck`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// For example `E0033`.
    pub code: String,
    /// `error` or `warning`.
    pub severity: String,
    pub message: String,
    /// 1-based line in the checked file; 0: no line.
    pub line: u32,
    pub hint: String,
}

impl Diagnostic {
    /// `E0033: <message>`, as shown in the editor.
    pub fn text(&self) -> String {
        format!("{}: {}", self.code, self.message)
    }

    pub fn is_error(&self) -> bool {
        self.severity == "error"
    }
}

/// Reads the JSON report of `lohuwika-libcheck check --format=json`.
pub fn parse_libcheck_json(text: &str) -> Result<Vec<Diagnostic>, Error> {
    let failed = |reason: String| Error::LibcheckFailed { reason };
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|error| failed(format!("unreadable report: {error}")))?;
    let schema = value
        .get("schema")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if schema != SCHEMA {
        return Err(failed(format!(
            "unknown report schema '{schema}', expected '{SCHEMA}'"
        )));
    }
    let list = value
        .get("diagnostics")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| failed("unreadable report: no diagnostics list".to_string()))?;
    let text_of = |item: &serde_json::Value, key: &str| {
        item.get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Ok(list
        .iter()
        .map(|item| Diagnostic {
            code: text_of(item, "code"),
            severity: text_of(item, "severity"),
            message: text_of(item, "message"),
            line: item
                .get("line")
                .and_then(serde_json::Value::as_u64)
                .and_then(|line| u32::try_from(line).ok())
                .unwrap_or(0),
            hint: text_of(item, "hint"),
        })
        .collect())
}

/// Checks one part file. The GUI uses [`CliChecker`], tests a fake.
pub trait PartChecker: Send + Sync {
    fn check(&self, file: &Path) -> Result<Vec<Diagnostic>, Error>;
}

/// `lohuwika-libcheck`: next to `lohuwika_path` (program or folder), else next to
/// `LOHUWIKA_BIN`, else in `PATH`.
pub fn find_libcheck(
    lohuwika_path: Option<&Path>,
    env: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Result<PathBuf, Error> {
    let dirs = lohuwika_dirs(lohuwika_path, env, path_var);
    [LIBCHECK_PROGRAM, LIBCHECK_PROGRAM_OLD]
        .iter()
        .map(|program| exe_name(program))
        .find_map(|name| {
            dirs.iter()
                .map(|dir| dir.join(&name))
                .find(|candidate| candidate.is_file())
        })
        .ok_or(Error::LibcheckNotFound)
}

/// Runs the real `lohuwika-libcheck` as its own process.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliChecker {
    program: Option<PathBuf>,
    lohuwika_path: Option<PathBuf>,
}

impl CliChecker {
    /// Finds the program on every check (see [`find_libcheck`]), so a later
    /// install is picked up without restart.
    pub const fn new(lohuwika_path: Option<PathBuf>) -> Self {
        Self {
            program: None,
            lohuwika_path,
        }
    }

    /// Uses exactly `program`.
    pub const fn with_program(program: PathBuf) -> Self {
        Self {
            program: Some(program),
            lohuwika_path: None,
        }
    }

    fn program(&self) -> Result<PathBuf, Error> {
        match &self.program {
            Some(program) => Ok(program.clone()),
            None => find_libcheck(
                self.lohuwika_path.as_deref(),
                crate::run::engine_env().as_deref(),
                std::env::var_os("PATH").as_deref(),
            ),
        }
    }
}

impl PartChecker for CliChecker {
    fn check(&self, file: &Path) -> Result<Vec<Diagnostic>, Error> {
        let program = self.program()?;
        let output = Command::new(&program)
            .arg("check")
            .arg("--format=json")
            .arg(file)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => Error::LibcheckNotFound,
                _ => Error::LibcheckFailed {
                    reason: format!("cannot start '{}': {error}", program.display()),
                },
            })?;
        // Exit 0: no errors, 1: errors found; both write the report.
        match output.status.code() {
            Some(0 | 1) => parse_libcheck_json(&String::from_utf8_lossy(&output.stdout)),
            code => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let line = stderr
                    .lines()
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or_default()
                    .trim();
                let status = code.map_or_else(
                    || "ended without exit code".to_string(),
                    |code| format!("exit code {code}"),
                );
                Err(Error::LibcheckFailed {
                    reason: if line.is_empty() {
                        status
                    } else {
                        format!("{status}: {line}")
                    },
                })
            }
        }
    }
}
