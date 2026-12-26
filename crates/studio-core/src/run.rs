// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Simulation runs (studio#004). Studio starts the `lohuwika` program as its own
//! process (`lohuwika run -o <result> --report json <report> --threads <n|auto>
//! <case>`); it holds no engine logic. `--threads` is always passed, also for
//! `auto` (studio#006). `--progress=json --progress-interval 0.1` is always
//! passed too; the progress lines on standard error feed [`Progress`]
//! (studio#005). A firmware run (studio#009) starts lohuwika-emu first and adds
//! `--cosim <file> --events <file>`.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::Instant;

use crate::cosim::{
    CaseFirmware, EMU_END_GRACE, EmuProcess, Listen, cosim_path, cosim_toml, events_path,
    firmware_stop_line,
};
use crate::library::exe_name;
use crate::probe::find_emu;
use crate::progress::{
    LINE_LIMIT, PROGRESS_ARGS, Progress, StderrLine, classify_line, progress_unsupported,
    read_lines,
};
use crate::project::{civil_from_days, now_seconds};
use crate::run_report::report_path;
use crate::threads::{THREADS_OPTION, Threads, threads_unsupported};
use crate::{CompatCheck, Error, Status};

/// Name of the engine program searched in `PATH`.
pub const ENGINE_PROGRAM: &str = "lohuwika";

/// Environment variable with the path of the engine program.
pub const ENGINE_ENV: &str = "LOHUWIKA_BIN";

/// Old name of the engine program, searched after [`ENGINE_PROGRAM`].
pub const ENGINE_PROGRAM_OLD: &str = "mspice"; // alter-name-fallback

/// Old environment variable, read when [`ENGINE_ENV`] is not set.
pub const ENGINE_ENV_OLD: &str = "MSPICE_BIN"; // alter-name-fallback

/// Value of `LOHUWIKA_BIN`, else of the old `MSPICE_BIN`; empty counts as unset. // alter-name-fallback
pub fn engine_env() -> Option<OsString> {
    engine_env_with(|name| std::env::var_os(name))
}

/// As [`engine_env`] with a given lookup of environment variables.
pub fn engine_env_with(get: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    [ENGINE_ENV, ENGINE_ENV_OLD]
        .iter()
        .filter_map(|name| get(name))
        .find(|value| !value.is_empty())
}

/// Extension of result files: `lohuwika run -o` writes CSV.
pub const RESULT_EXTENSION: &str = "csv";

/// Exit code of `lohuwika run` when a `.check` failed: the run itself is fine
/// (studio#014 R4).
pub const EXIT_CHECKS_FAILED: i32 = 3;

/// What to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRequest {
    /// Netlist of the case.
    pub case: PathBuf,
    /// Folder for the result, normally `<project>/results`.
    pub results_dir: PathBuf,
}

/// A started run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunHandle {
    pub case: PathBuf,
    /// Result file of this run (complete only after `Finished`).
    pub result: PathBuf,
}

/// State of the run, as returned by [`Runner::poll`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunEvent {
    /// No run started yet.
    Idle,
    Running,
    Finished {
        result: PathBuf,
    },
    /// Stopped by the user; the incomplete result file is removed.
    Stopped,
    /// The engine ended with an error; no result file is kept.
    Failed {
        error: Error,
    },
    /// The firmware simulation stopped during the run (studio#009, `STU083`):
    /// `result` holds the samples up to the stop.
    Partial {
        result: PathBuf,
        error: Error,
    },
}

/// Starts, stops and watches one run at a time. Never blocks the caller.
pub trait Runner {
    /// Starts a run. Errors leave the runner as it was.
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error>;
    /// Ends the running process; the next `poll` gives `Stopped` once it is gone.
    fn stop(&mut self);
    /// State now. After the end, the end state stays until the next `start`.
    fn poll(&mut self) -> RunEvent;
    /// New `lohuwika_path` setting, used from the next `start`.
    fn set_engine_setting(&mut self, _setting: Option<PathBuf>) {}
    /// Core setting of the project, used from the next `start` (studio#006).
    fn set_threads(&mut self, _threads: Threads) {}
    /// Lines of standard error read since the last call (studio#005), in
    /// order. All lines of a run are given before or with the call after
    /// the `poll` that sees its end.
    fn take_lines(&mut self) -> Vec<StderrLine> {
        Vec::new()
    }
    /// Standard error of the last ended run without the progress lines; empty
    /// before (studio#015).
    fn stderr(&self) -> String {
        String::new()
    }
    /// Check report of the last finished run, if the runner asks for one
    /// (studio#014). `None` before, and after `Stopped` or `Failed`.
    fn report(&self) -> Option<PathBuf> {
        None
    }
    /// Firmware of the next runs (studio#009); `None`: circuit only (R4).
    fn set_firmware(&mut self, _firmware: Option<CaseFirmware>) {}
    /// Pin events file of the last firmware run with a result (`Finished`
    /// or `Partial`), for studio#010. `None` otherwise.
    fn events(&self) -> Option<PathBuf> {
        None
    }
}

/// Engine program: `setting`, else `env` (`LOHUWIKA_BIN`), else `lohuwika` in the
/// folders of `path_var` (`PATH`).
pub fn find_engine(
    setting: Option<&Path>,
    env: Option<&OsStr>,
    path_var: Option<&OsStr>,
) -> Result<PathBuf, Error> {
    if let Some(path) = setting {
        return Ok(path.to_path_buf());
    }
    if let Some(path) = env.filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let dirs: Vec<PathBuf> = path_var
        .map(std::env::split_paths)
        .into_iter()
        .flatten()
        .collect();
    [ENGINE_PROGRAM, ENGINE_PROGRAM_OLD]
        .iter()
        .map(|program| exe_name(program))
        .find_map(|name| {
            dirs.iter()
                .map(|dir| dir.join(&name))
                .find(|candidate| candidate.is_file())
        })
        .ok_or_else(|| Error::EngineNotFound {
            program: ENGINE_PROGRAM.to_string(),
        })
}

/// UTC time `YYYYMMDDTHHMMSSZ` of `seconds` since 1970 (no `:`: file names on Windows).
pub fn utc_stamp(seconds: u64) -> String {
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let (year, month, day) = civil_from_days(days);
    let rest = seconds % 86_400;
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// New result file `<dir>/<case stem>-<UTC time>.csv`, made empty so no later
/// run takes the same name. An existing file of the same second gets a suffix
/// `-2`, `-3`, ...; no file is ever overwritten.
pub fn reserve_result(dir: &Path, case: &Path, seconds: u64) -> Result<PathBuf, Error> {
    let stem = case
        .file_stem()
        .map_or_else(|| "case".to_string(), |s| s.to_string_lossy().into_owned());
    let stamp = utc_stamp(seconds);
    for n in 1_u32.. {
        let name = if n == 1 {
            format!("{stem}-{stamp}.{RESULT_EXTENSION}")
        } else {
            format!("{stem}-{stamp}-{n}.{RESULT_EXTENSION}")
        };
        let path = dir.join(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(_) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(Error::cannot_write(&path, &error)),
        }
    }
    Err(Error::CannotWrite {
        path: dir.to_path_buf(),
        reason: "no free result name".to_string(),
    })
}

/// The process of a running run.
struct Active {
    child: Child,
    result: PathBuf,
    /// Thread that reads standard error; gives the text lines at the end.
    stderr: Option<JoinHandle<String>>,
    lines: Receiver<StderrLine>,
    stopping: bool,
    /// Firmware run: the emu process (studio#009).
    emu: Option<EmuProcess>,
}

/// Firmware run before the engine starts: the emu is starting.
struct Starting {
    emu: EmuProcess,
    engine: PathBuf,
    case: PathBuf,
    result: PathBuf,
    firmware: CaseFirmware,
    threads: Threads,
    stopping: bool,
}

/// Firmware run after the engine ended: the emu has [`EMU_END_GRACE`] to end.
struct Ending {
    emu: EmuProcess,
    deadline: Instant,
    event: RunEvent,
}

/// [`Runner`] that starts the `lohuwika` program.
pub struct CliRunner {
    setting: Option<PathBuf>,
    env: Option<OsString>,
    path_var: Option<OsString>,
    active: Option<Active>,
    last: RunEvent,
    last_stderr: String,
    last_report: Option<PathBuf>,
    emu_env: Option<OsString>,
    firmware: Option<CaseFirmware>,
    starting: Option<Starting>,
    ending: Option<Ending>,
    last_events: Option<PathBuf>,
    threads: Threads,
    /// Lines of the ended run not yet taken.
    pending: Vec<StderrLine>,
}

impl CliRunner {
    /// `setting`: the `lohuwika_path` setting, if set. `LOHUWIKA_BIN` and `PATH`
    /// are read now.
    pub fn new(setting: Option<PathBuf>) -> Self {
        Self::with_lookup(setting, engine_env(), std::env::var_os("PATH"))
            .with_emu(std::env::var_os(crate::EMU_ENV))
    }

    /// Value of `LOHUWIKA_EMU_BIN` (studio#009); `None`: `PATH` only.
    #[must_use]
    pub fn with_emu(mut self, emu: Option<OsString>) -> Self {
        self.emu_env = emu;
        self
    }

    /// As [`Self::new`] with given values of `LOHUWIKA_BIN` and `PATH`.
    pub const fn with_lookup(
        setting: Option<PathBuf>,
        env: Option<OsString>,
        path_var: Option<OsString>,
    ) -> Self {
        Self {
            setting,
            env,
            path_var,
            active: None,
            last: RunEvent::Idle,
            last_stderr: String::new(),
            last_report: None,
            emu_env: None,
            firmware: None,
            starting: None,
            ending: None,
            last_events: None,
            threads: Threads::Auto,
            pending: Vec::new(),
        }
    }

    fn engine(&self) -> Result<PathBuf, Error> {
        find_engine(
            self.setting.as_deref(),
            self.env.as_deref(),
            self.path_var.as_deref(),
        )
    }
}

/// First line of the engine's standard error, without the line end.
fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or("").trim_end().to_string()
}

impl Runner for CliRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        if self.active.is_some() {
            return Err(Error::RunActive);
        }
        if !request.case.is_file() {
            return Err(Error::CaseNotFound { path: request.case });
        }
        if self.starting.is_some() || self.ending.is_some() {
            return Err(Error::RunActive);
        }
        let engine = self.engine()?;
        if let Some(firmware) = self.firmware.clone() {
            // R2: the engine starts once the emu listens (`poll`).
            let emu = find_emu(self.emu_env.as_deref(), self.path_var.as_deref())
                .ok_or(Error::EmuNotFound)?;
            let result = reserve_result(&request.results_dir, &request.case, now_seconds())?;
            let process = match EmuProcess::spawn(&emu, &firmware.target, &firmware.file) {
                Ok(process) => process,
                Err(error) => {
                    let _ = fs::remove_file(&result);
                    return Err(error);
                }
            };
            self.starting = Some(Starting {
                emu: process,
                engine,
                case: request.case.clone(),
                result: result.clone(),
                firmware,
                threads: self.threads,
                stopping: false,
            });
        } else {
            let result = reserve_result(&request.results_dir, &request.case, now_seconds())?;
            match spawn_engine(&engine, &result, &request.case, self.threads, &[]) {
                Ok(active) => self.active = Some(active),
                Err(error) => {
                    let _ = fs::remove_file(&result);
                    return Err(error);
                }
            }
        }
        self.pending.clear();
        let result = self
            .active
            .as_ref()
            .map(|active| active.result.clone())
            .or_else(|| self.starting.as_ref().map(|s| s.result.clone()))
            .unwrap_or_default();
        self.last = RunEvent::Running;
        self.last_stderr.clear();
        self.last_report = None;
        self.last_events = None;
        Ok(RunHandle {
            case: request.case,
            result,
        })
    }

    fn stop(&mut self) {
        if let Some(active) = self.active.as_mut()
            && !active.stopping
        {
            // Ends the process at once (also a hanging one); the next `poll` sees it gone.
            // The emu loses its connection and ends; `poll` kills it after 2 s.
            let _ = active.child.kill();
            active.stopping = true;
        }
        if let Some(starting) = self.starting.as_mut() {
            starting.stopping = true;
        }
    }

    fn set_threads(&mut self, threads: Threads) {
        self.threads = threads;
    }

    fn set_firmware(&mut self, firmware: Option<CaseFirmware>) {
        self.firmware = firmware;
    }

    fn events(&self) -> Option<PathBuf> {
        self.last_events.clone()
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.setting = setting;
    }

    fn take_lines(&mut self) -> Vec<StderrLine> {
        let mut lines = std::mem::take(&mut self.pending);
        if let Some(active) = &self.active {
            lines.extend(active.lines.try_iter());
        }
        lines
    }

    fn stderr(&self) -> String {
        self.last_stderr.clone()
    }

    fn report(&self) -> Option<PathBuf> {
        self.last_report.clone()
    }

    fn poll(&mut self) -> RunEvent {
        if let Some(event) = self.poll_starting() {
            return event;
        }
        if let Some(ending) = self.ending.as_mut() {
            if !ending.emu.exited() && Instant::now() < ending.deadline {
                return RunEvent::Running;
            }
            // R3: what is left after 2 s is killed.
            ending.emu.kill();
            if let Some(ending) = self.ending.take() {
                self.last = ending.event;
            }
            return self.last.clone();
        }
        let Some(active) = self.active.as_mut() else {
            return self.last.clone();
        };
        let status = match active.child.try_wait() {
            Ok(None) => return RunEvent::Running,
            Ok(Some(status)) => Some(status),
            Err(_) => None,
        };
        let Some(active) = self.active.take() else {
            return self.last.clone();
        };
        let stderr = active
            .stderr
            .and_then(|thread| thread.join().ok())
            .unwrap_or_default();
        // The reader thread has ended: every line is in the channel now.
        self.pending.extend(active.lines.try_iter());
        self.last_stderr.clone_from(&stderr);
        let report = report_path(&active.result);
        let firmware = active.emu.is_some();
        // Exit 3: run ok, a check failed; the report says which (R4).
        let finished = status
            .is_some_and(|status| status.success() || status.code() == Some(EXIT_CHECKS_FAILED));
        let remove_all = |result: &Path| {
            let _ = fs::remove_file(result);
            let _ = fs::remove_file(report_path(result));
            if firmware {
                let _ = fs::remove_file(cosim_path(result));
                let _ = fs::remove_file(events_path(result));
            }
        };
        let event = if active.stopping {
            remove_all(&active.result);
            RunEvent::Stopped
        } else if finished {
            self.last_report = Some(report);
            if firmware {
                self.last_events = Some(events_path(&active.result));
            }
            RunEvent::Finished {
                result: active.result,
            }
        } else if let Some(line) = firmware_stop_line(&stderr).filter(|_| firmware) {
            // The CSV holds the samples up to the stop (LoHuWiKa cosim.md).
            let _ = fs::remove_file(&report);
            self.last_events = Some(events_path(&active.result));
            RunEvent::Partial {
                result: active.result,
                error: Error::FirmwareStopped { line },
            }
        } else {
            remove_all(&active.result);
            let code = status.and_then(|status| status.code());
            let error = if progress_unsupported(code, &stderr) {
                // No second try without the option (studio#005 R5).
                Error::ProgressUnsupported
            } else if threads_unsupported(code, &stderr) {
                Error::ThreadsUnsupported
            } else {
                Error::RunFailed {
                    line: first_line(&stderr),
                }
            };
            RunEvent::Failed { error }
        };
        match active.emu {
            Some(emu) => {
                self.ending = Some(Ending {
                    emu,
                    deadline: Instant::now() + EMU_END_GRACE,
                    event,
                });
                self.poll()
            }
            None => {
                self.last = event;
                self.last.clone()
            }
        }
    }
}

impl CliRunner {
    /// Firmware run while the emu starts: `None` when there is none.
    fn poll_starting(&mut self) -> Option<RunEvent> {
        let starting = self.starting.as_mut()?;
        let listen = if starting.stopping {
            None
        } else {
            match starting.emu.poll_listen() {
                Listen::Waiting => return Some(RunEvent::Running),
                Listen::Ready(address) => Some(Ok(address)),
                Listen::Failed(error) => Some(Err(error)),
            }
        };
        let mut starting = self.starting.take()?;
        let event = match listen {
            None => RunEvent::Stopped,
            Some(Ok(address)) => match start_cosim(&starting, &address) {
                Ok(mut active) => {
                    active.emu = Some(starting.emu);
                    self.active = Some(active);
                    return Some(RunEvent::Running);
                }
                Err(error) => RunEvent::Failed { error },
            },
            Some(Err(error)) => RunEvent::Failed { error },
        };
        starting.emu.kill();
        let _ = fs::remove_file(&starting.result);
        let _ = fs::remove_file(cosim_path(&starting.result));
        self.last = event;
        Some(self.last.clone())
    }
}

/// Writes the cosim file next to the result and starts
/// `lohuwika run --cosim <file> --events <file>` (R2).
fn start_cosim(starting: &Starting, address: &str) -> Result<Active, Error> {
    let pins = match &starting.firmware.pins {
        Some(path) => Some((
            path.as_path(),
            fs::read_to_string(path).map_err(|error| Error::PinMapUnreadable {
                path: path.clone(),
                reason: error.to_string(),
            })?,
        )),
        None => None,
    };
    let text = cosim_toml(
        pins.as_ref().map(|(path, text)| (*path, text.as_str())),
        address,
        &starting.firmware.target,
    )?;
    let cosim = cosim_path(&starting.result);
    fs::write(&cosim, text).map_err(|error| Error::cannot_write(&cosim, &error))?;
    let extra = [
        OsString::from("--cosim"),
        cosim.into_os_string(),
        OsString::from("--events"),
        events_path(&starting.result).into_os_string(),
    ];
    spawn_engine(
        &starting.engine,
        &starting.result,
        &starting.case,
        starting.threads,
        &extra,
    )
}

/// Starts `lohuwika run -o <result> --report json <report> --threads <n|auto>
/// [extra] <case>`.
fn spawn_engine(
    engine: &Path,
    result: &Path,
    case: &Path,
    threads: Threads,
    extra: &[OsString],
) -> Result<Active, Error> {
    let spawned = Command::new(engine)
        .arg("run")
        .arg("-o")
        .arg(result)
        .args(["--report", "json"])
        .arg(report_path(result))
        .arg(THREADS_OPTION)
        .arg(threads.to_string())
        .args(PROGRESS_ARGS)
        .args(extra)
        .arg(case)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = spawned.map_err(|error| Error::CannotStartEngine {
        path: engine.to_path_buf(),
        reason: error.to_string(),
    })?;
    // Read standard error on its own thread: a full pipe would stop the engine.
    // Each line goes to the GUI at once; the text lines are also kept.
    let (sender, lines) = channel();
    let stderr = child.stderr.take().map(|pipe| {
        std::thread::spawn(move || {
            let mut text = String::new();
            read_lines(pipe, LINE_LIMIT, |raw| {
                let line = classify_line(raw);
                if let StderrLine::Text(line) = &line {
                    text.push_str(line);
                    text.push('\n');
                }
                // The receiver is gone only when the runner is dropped.
                let _ = sender.send(line);
            });
            text
        })
    });
    Ok(Active {
        child,
        result: result.to_path_buf(),
        stderr,
        lines,
        stopping: false,
        emu: None,
    })
}

impl Drop for CliRunner {
    /// Studio closed while running: end the process first, no orphan, no partial file.
    fn drop(&mut self) {
        if let Some(mut active) = self.active.take() {
            let _ = active.child.kill();
            let _ = active.child.wait();
            let _ = fs::remove_file(&active.result);
            let _ = fs::remove_file(report_path(&active.result));
            if active.emu.is_some() {
                let _ = fs::remove_file(cosim_path(&active.result));
                let _ = fs::remove_file(events_path(&active.result));
            }
        }
        if let Some(starting) = self.starting.take() {
            let _ = fs::remove_file(&starting.result);
        }
        // Dropping `EmuProcess` kills the emu and its children.
        self.ending = None;
    }
}

/// Run state of the open project as the GUI shows it: one run at a time.
pub struct RunControl {
    runner: Box<dyn Runner>,
    state: RunEvent,
    case: Option<PathBuf>,
    /// Result file the runner reserved for the current or last run.
    result: Option<PathBuf>,
    error: Option<Error>,
    /// Engine check before each run (studio#007 R3); `None`: no check.
    check: Option<CompatCheck>,
    engine_status: Option<Status>,
    /// Firmware of the next run (studio#009).
    firmware: Option<CaseFirmware>,
    emu_status: Option<Status>,
    /// Progress of the current or last run (studio#005).
    progress: Progress,
}

impl RunControl {
    pub fn new(runner: Box<dyn Runner>) -> Self {
        Self {
            runner,
            state: RunEvent::Idle,
            case: None,
            result: None,
            error: None,
            check: None,
            engine_status: None,
            firmware: None,
            emu_status: None,
            progress: Progress::new(),
        }
    }

    /// Firmware of the next runs (studio#009, R1); `None`: circuit only (R4).
    /// Paths must be absolute or relative to the working folder.
    pub fn set_firmware(&mut self, firmware: Option<CaseFirmware>) {
        self.firmware.clone_from(&firmware);
        self.runner.set_firmware(firmware);
    }

    /// lohuwika-emu state of the check before the last firmware run.
    pub const fn emu_status(&self) -> Option<&Status> {
        self.emu_status.as_ref()
    }

    /// Pin events file of the last firmware run with a result (studio#010).
    pub fn events(&self) -> Option<PathBuf> {
        self.runner.events()
    }

    /// Checks the engine version before each run; an `Incompatible` or
    /// `Unknown` engine is not started (studio#007).
    #[must_use]
    pub fn with_check(mut self, check: CompatCheck) -> Self {
        self.check = Some(check);
        self
    }

    /// Replaces the engine check.
    pub fn set_check(&mut self, check: CompatCheck) {
        self.check = Some(check);
    }

    /// Engine state of the check before the last run request.
    pub const fn engine_status(&self) -> Option<&Status> {
        self.engine_status.as_ref()
    }

    /// Starts `case`; results go to `results_dir`. A start error is kept in
    /// [`Self::error`] and the state does not change.
    pub fn run(&mut self, case: &Path, results_dir: &Path) {
        if self.state == RunEvent::Running {
            self.error = Some(Error::RunActive);
            return;
        }
        if let Some(check) = &self.check {
            let status = check.engine();
            let blocked = status.blocks();
            if blocked {
                self.error.clone_from(&status.error);
            }
            self.engine_status = Some(status);
            if blocked {
                return;
            }
            // studio#007 R3: check before each emu connection.
            if self.firmware.is_some() {
                let (status, error) = check.emu_connect();
                self.emu_status = Some(status);
                if error.is_some() {
                    self.error = error;
                    return;
                }
            }
        }
        match self.runner.start(RunRequest {
            case: case.to_path_buf(),
            results_dir: results_dir.to_path_buf(),
        }) {
            Ok(handle) => {
                self.case = Some(handle.case);
                self.result = Some(handle.result);
                self.state = RunEvent::Running;
                self.error = None;
                self.progress = Progress::new();
            }
            Err(error) => self.error = Some(error),
        }
    }

    pub fn stop(&mut self) {
        self.runner.stop();
    }

    /// New `lohuwika_path` setting for the next run.
    pub fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        if let Some(check) = &self.check {
            check.prober().set_engine_setting(setting.clone());
        }
        self.runner.set_engine_setting(setting);
    }

    /// Core setting for the next run (studio#006). A run going now keeps
    /// its value.
    pub fn set_threads(&mut self, threads: Threads) {
        self.runner.set_threads(threads);
    }

    /// Updates the state and the progress; call once per frame.
    pub fn poll(&mut self) -> &RunEvent {
        let was_running = self.state == RunEvent::Running;
        self.state = self.runner.poll();
        for line in self.runner.take_lines() {
            self.progress.apply(line);
        }
        if was_running && self.state != RunEvent::Running {
            self.progress.finish(&self.state);
        }
        &self.state
    }

    /// Progress of the current or last run.
    pub const fn progress(&self) -> &Progress {
        &self.progress
    }

    pub const fn state(&self) -> &RunEvent {
        &self.state
    }

    pub fn is_running(&self) -> bool {
        self.state == RunEvent::Running
    }

    /// Case of the current or last run.
    pub fn case(&self) -> Option<&Path> {
        self.case.as_deref()
    }

    /// Result file of the run going now; `None` when no run is going. The
    /// file exists from the start but is complete only at the end
    /// (studio#028).
    pub fn running_result(&self) -> Option<&Path> {
        self.result.as_deref().filter(|_| self.is_running())
    }

    /// Whole standard error of the last ended run.
    pub fn stderr(&self) -> String {
        self.runner.stderr()
    }

    /// Check report of the last finished run (studio#014).
    pub fn report(&self) -> Option<PathBuf> {
        self.runner.report()
    }

    /// Last start error (`STU030`, `STU032` to `STU034`, `STU060`, `STU063`),
    /// until the next start.
    pub const fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }
}

impl Drop for RunControl {
    fn drop(&mut self) {
        self.runner.stop();
    }
}

/// Cases of a project: the files in its `cases` folder, sorted by name,
/// without hidden files (name starting with `.`).
pub fn cases(cases_dir: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = fs::read_dir(cases_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            !path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        })
        .collect();
    list.sort();
    list
}

/// Result files of a project, newest name first.
pub fn results(results_dir: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = fs::read_dir(results_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file() && path.extension() == Some(OsString::from(RESULT_EXTENSION).as_os_str())
        })
        .collect();
    list.sort();
    list.reverse();
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamps() {
        assert_eq!(utc_stamp(0), "19700101T000000Z");
        assert_eq!(utc_stamp(1_796_986_335), "20261211T105215Z");
    }

    #[test]
    fn first_line_without_line_end() {
        assert_eq!(first_line("boom\r\nmore\n"), "boom");
        assert_eq!(first_line(""), "");
    }
}
