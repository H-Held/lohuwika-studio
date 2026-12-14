// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! "Check" of a case without simulation (studio#015, R4): `lohuwika check
//! <case>`, only if the LoHuWiKa program offers it. LoHuWiKa `dev` (2026-12-14)
//! has no such command; then the button stays hidden. Whether it exists is
//! read from `lohuwika --help`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::Error;
use crate::run::{ENGINE_ENV, find_engine};

/// Command word of the check.
pub const CHECK_COMMAND: &str = "check";

/// True if the `--help` text of LoHuWiKa lists the check command: a usage line
/// `lohuwika check ...`.
pub fn offers_check(help: &str) -> bool {
    help.lines().any(|line| {
        let mut words = line.split_whitespace();
        words.next() == Some("lohuwika") && words.next() == Some(CHECK_COMMAND)
    })
}

/// End of a check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckOutcome {
    /// Exit code 0.
    pub success: bool,
    /// Standard error of LoHuWiKa.
    pub stderr: String,
}

/// Asks the engine. Both calls block; [`CaseCheck`] runs them on a thread.
pub trait CaseChecker: Send + Sync {
    /// Does the engine offer the check command?
    fn offered(&self) -> bool;
    /// Checks `case` without simulation.
    fn check(&self, case: &Path) -> Result<CheckOutcome, Error>;
}

/// [`CaseChecker`] that starts the `lohuwika` program.
pub struct CliCaseChecker {
    engine: Result<PathBuf, Error>,
}

impl CliCaseChecker {
    /// `setting`: the `lohuwika_path` setting. `LOHUWIKA_BIN` and `PATH` are read now.
    pub fn new(setting: Option<PathBuf>) -> Self {
        Self {
            engine: find_engine(
                setting.as_deref(),
                std::env::var_os(ENGINE_ENV).as_deref(),
                std::env::var_os("PATH").as_deref(),
            ),
        }
    }

    /// Checker for the given engine program.
    pub const fn with_engine(engine: PathBuf) -> Self {
        Self { engine: Ok(engine) }
    }
}

impl CaseChecker for CliCaseChecker {
    fn offered(&self) -> bool {
        let Ok(engine) = &self.engine else {
            return false;
        };
        Command::new(engine)
            .arg("--help")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|out| offers_check(&String::from_utf8_lossy(&out.stdout)))
    }

    fn check(&self, case: &Path) -> Result<CheckOutcome, Error> {
        let engine = self.engine.clone()?;
        let out = Command::new(&engine)
            .arg(CHECK_COMMAND)
            .arg(case)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .output()
            .map_err(|error| Error::CannotStartEngine {
                path: engine,
                reason: error.to_string(),
            })?;
        Ok(CheckOutcome {
            success: out.status.success(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}

/// Check state for the GUI: asks the engine on threads, never blocks.
pub struct CaseCheck {
    checker: Arc<dyn CaseChecker>,
    offered: Option<bool>,
    probe: Option<Receiver<bool>>,
    job: Option<(PathBuf, Receiver<Result<CheckOutcome, Error>>)>,
}

impl CaseCheck {
    /// Nothing runs before the first [`Self::offered`].
    pub fn new(checker: Arc<dyn CaseChecker>) -> Self {
        Self {
            checker,
            offered: None,
            probe: None,
            job: None,
        }
    }

    /// True once the engine has said it offers the check. False while
    /// unknown: the first call starts the question.
    pub fn offered(&mut self) -> bool {
        if let Some(offered) = self.offered {
            return offered;
        }
        let probe = self.probe.get_or_insert_with(|| {
            let (send, receive) = mpsc::channel();
            let checker = Arc::clone(&self.checker);
            std::thread::spawn(move || {
                let _ = send.send(checker.offered());
            });
            receive
        });
        match probe.try_recv() {
            Ok(offered) => self.offered = Some(offered),
            Err(TryRecvError::Disconnected) => self.offered = Some(false),
            Err(TryRecvError::Empty) => {}
        }
        if self.offered.is_some() {
            self.probe = None;
        }
        self.offered.unwrap_or(false)
    }

    /// True while the engine has not answered [`Self::offered`] yet.
    pub const fn asking(&self) -> bool {
        self.offered.is_none()
    }

    /// Starts the check of `case`. False while a check runs.
    pub fn start(&mut self, case: &Path) -> bool {
        if self.job.is_some() {
            return false;
        }
        let (send, receive) = mpsc::channel();
        let checker = Arc::clone(&self.checker);
        let path = case.to_path_buf();
        std::thread::spawn(move || {
            let _ = send.send(checker.check(&path));
        });
        self.job = Some((case.to_path_buf(), receive));
        true
    }

    pub const fn is_running(&self) -> bool {
        self.job.is_some()
    }

    /// The case and result of the check once it ended; `None` before.
    pub fn poll(&mut self) -> Option<(PathBuf, Result<CheckOutcome, Error>)> {
        let (_, receive) = self.job.as_ref()?;
        let result = match receive.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(Error::RunFailed {
                line: "check ended without a result".to_string(),
            }),
        };
        self.job.take().map(|(case, _)| (case, result))
    }
}
