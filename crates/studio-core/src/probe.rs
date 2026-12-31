// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Version probes (studio#007 R2): start `lohuwika --version --json`
//! (LoHuWiKa#020) or `lohuwika-emu --version --json` (emu#003) as own process,
//! at most [`PROBE_TIMEOUT`], and read the versions from the JSON line. Studio
//! invents no version value.

use std::ffi::{OsStr, OsString};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::compat::ProtocolRange;
use crate::library::exe_name;
use crate::run::{engine_env, find_engine};
use crate::{Error, Version};

/// Time limit of one probe.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// Name of the emulator program searched in `PATH`.
pub const EMU_PROGRAM: &str = "lohuwika-emu";

/// Environment variable with the path of the emulator program.
pub const EMU_ENV: &str = "LOHUWIKA_EMU_BIN";

/// Arguments of both version probes.
pub const VERSION_ARGS: [&str; 2] = ["--version", "--json"];

/// Versions of `lohuwika --version --json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineInfo {
    /// Field `version` as printed (SemVer, e.g. `0.1.0-dev`).
    pub version: String,
    /// Field `api`.
    pub api: Version,
}

/// Versions of `lohuwika-emu --version --json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmuInfo {
    /// Field `version` as printed.
    pub version: String,
    /// Field `protocol` (`min`, `max`).
    pub protocol: ProtocolRange,
}

/// How the probed program ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Exit code; `None` when ended by a signal.
    Exit(Option<i32>),
    /// Killed after [`PROBE_TIMEOUT`].
    TimedOut,
    /// Exists, but could not be started.
    NotStarted,
}

/// Output that cannot be read (state `Unknown`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unknown {
    pub ended: Ended,
    /// Why the output is not readable; `None` after a time-out.
    pub reason: Option<String>,
    /// First line of standard output, else of standard error, as printed.
    pub first_line: String,
}

/// Result of a probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Probe<T> {
    Found(T),
    NotFound,
    Unknown(Unknown),
}

impl<T> Probe<T> {
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Probe<U> {
        match self {
            Self::Found(value) => Probe::Found(f(value)),
            Self::NotFound => Probe::NotFound,
            Self::Unknown(unknown) => Probe::Unknown(unknown),
        }
    }
}

/// Asks the programs for their versions. May block up to [`PROBE_TIMEOUT`].
pub trait Prober: Send + Sync {
    fn probe_engine(&self) -> Probe<EngineInfo>;
    fn probe_emu(&self) -> Probe<EmuInfo>;
    /// New `lohuwika_path` setting, used from the next probe.
    fn set_engine_setting(&self, _setting: Option<PathBuf>) {}
}

/// Output of a finished (or killed) process.
pub(crate) struct Output {
    pub(crate) ended: Ended,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

/// Starts `program --version --json` and waits at most `timeout`; kills it
/// then. `None`: program not found.
fn run_version(program: &Path, timeout: Duration) -> Option<Output> {
    run_program(program, &VERSION_ARGS, timeout)
}

/// Starts `program` with `args` and waits at most `timeout`; kills it then.
/// `None`: program not found.
pub(crate) fn run_program(program: &Path, args: &[&str], timeout: Duration) -> Option<Output> {
    let spawned = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            return Some(Output {
                ended: Ended::NotStarted,
                stdout: String::new(),
                stderr: error.to_string(),
            });
        }
    };
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        let (sender, receiver) = mpsc::channel();
        if let Some(mut pipe) = pipe {
            std::thread::spawn(move || {
                let mut bytes = Vec::new();
                let _ = pipe.read_to_end(&mut bytes);
                let _ = sender.send(String::from_utf8_lossy(&bytes).into_owned());
            });
        }
        receiver
    };
    let stdout = read(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let stderr = read(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let deadline = Instant::now() + timeout;
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ended::Exit(status.code()),
            Ok(None) if Instant::now() < deadline => sleep(Duration::from_millis(10)),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break Ended::TimedOut;
            }
        }
    };
    // A child of the program could keep a pipe open: do not wait for it long.
    let collect = |receiver: mpsc::Receiver<String>| {
        receiver
            .recv_timeout(Duration::from_millis(500))
            .unwrap_or_default()
    };
    Some(Output {
        ended,
        stdout: collect(stdout),
        stderr: collect(stderr),
    })
}

/// First line of `text`, without the line end.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("").trim_end_matches('\r')
}

/// Reads the JSON object of the first output line; `fields` picks the
/// versions. Any problem gives `Unknown`.
fn read_output<T>(
    output: Option<Output>,
    fields: impl FnOnce(&serde_json::Map<String, serde_json::Value>) -> Result<T, String>,
) -> Probe<T> {
    let Some(output) = output else {
        return Probe::NotFound;
    };
    let line = if output.stdout.trim().is_empty() {
        first_line(&output.stderr)
    } else {
        first_line(&output.stdout)
    }
    .to_string();
    let unknown = |reason: Option<String>| {
        Probe::Unknown(Unknown {
            ended: output.ended.clone(),
            reason,
            first_line: line.clone(),
        })
    };
    match output.ended {
        Ended::TimedOut => return unknown(None),
        Ended::NotStarted => return unknown(Some(format!("cannot start: {}", output.stderr))),
        Ended::Exit(Some(0)) => {}
        Ended::Exit(_) => return unknown(Some("the program ended with an error".to_string())),
    }
    let parsed = serde_json::from_str::<serde_json::Value>(first_line(&output.stdout));
    match parsed {
        Ok(serde_json::Value::Object(map)) => match fields(&map) {
            Ok(value) => Probe::Found(value),
            Err(reason) => unknown(Some(reason)),
        },
        _ => unknown(Some("the output is not a JSON object".to_string())),
    }
}

fn text_field<'a>(
    map: &'a serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<&'a str, String> {
    match map.get(name) {
        None => Err(format!("field '{name}' is missing")),
        Some(value) => value
            .as_str()
            .ok_or_else(|| format!("field '{name}' is not a text")),
    }
}

fn whole_number(value: Option<&serde_json::Value>, name: &str) -> Result<u32, String> {
    value
        .ok_or_else(|| format!("field '{name}' is missing"))?
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| format!("field '{name}' is not a whole number"))
}

/// Versions from the output line of `lohuwika --version --json`; extra fields
/// are ignored.
pub fn parse_engine(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<EngineInfo, String> {
    let version = text_field(map, "version")?.to_string();
    let api = text_field(map, "api")?;
    let api = Version::parse(api)
        .map_err(|error: Error| format!("field 'api': {error} ({})", error.code()))?;
    Ok(EngineInfo { version, api })
}

/// Versions from the output line of `lohuwika-emu --version --json`; extra
/// fields are ignored.
pub fn parse_emu(map: &serde_json::Map<String, serde_json::Value>) -> Result<EmuInfo, String> {
    let version = text_field(map, "version")?.to_string();
    let protocol = map
        .get("protocol")
        .ok_or_else(|| "field 'protocol' is missing".to_string())?
        .as_object()
        .ok_or_else(|| "field 'protocol' is not an object".to_string())?;
    let min = whole_number(protocol.get("min"), "protocol.min")?;
    let max = whole_number(protocol.get("max"), "protocol.max")?;
    let protocol = ProtocolRange::new(min, max)
        .ok_or_else(|| format!("field 'protocol': min {min} is greater than max {max}"))?;
    Ok(EmuInfo { version, protocol })
}

/// Probes the engine program `program` (R2).
pub fn probe_engine(program: &Path) -> Probe<EngineInfo> {
    read_output(run_version(program, PROBE_TIMEOUT), parse_engine)
}

/// Probes the emulator program `program` (R2).
pub fn probe_emu(program: &Path) -> Probe<EmuInfo> {
    read_output(run_version(program, PROBE_TIMEOUT), parse_emu)
}

/// Emulator program: `env` (`LOHUWIKA_EMU_BIN`), else `lohuwika-emu` in the
/// folders of `path_var` (`PATH`). `None`: not found.
pub fn find_emu(env: Option<&OsStr>, path_var: Option<&OsStr>) -> Option<PathBuf> {
    if let Some(path) = env.filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(path));
    }
    let name = exe_name(EMU_PROGRAM);
    path_var
        .map(std::env::split_paths)
        .into_iter()
        .flatten()
        .map(|dir| dir.join(&name))
        .find(|candidate| candidate.is_file())
}

/// [`Prober`] that starts the real programs, found as the runner finds the
/// engine (setting, `LOHUWIKA_BIN`, `PATH`) and the emulator
/// (`LOHUWIKA_EMU_BIN`, `PATH`).
pub struct CliProber {
    setting: Mutex<Option<PathBuf>>,
    engine_env: Option<OsString>,
    emu_env: Option<OsString>,
    path_var: Option<OsString>,
}

impl CliProber {
    /// `setting`: the `lohuwika_path` setting. Environment is read now.
    pub fn new(setting: Option<PathBuf>) -> Self {
        Self::with_lookup(
            setting,
            engine_env(),
            std::env::var_os(EMU_ENV),
            std::env::var_os("PATH"),
        )
    }

    /// As [`Self::new`] with given values of `LOHUWIKA_BIN`,
    /// `LOHUWIKA_EMU_BIN` and `PATH`.
    pub const fn with_lookup(
        setting: Option<PathBuf>,
        engine_env: Option<OsString>,
        emu_env: Option<OsString>,
        path_var: Option<OsString>,
    ) -> Self {
        Self {
            setting: Mutex::new(setting),
            engine_env,
            emu_env,
            path_var,
        }
    }
}

impl Prober for CliProber {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        let setting = self
            .setting
            .lock()
            .map(|setting| setting.clone())
            .unwrap_or_default();
        match find_engine(
            setting.as_deref(),
            self.engine_env.as_deref(),
            self.path_var.as_deref(),
        ) {
            Ok(program) => probe_engine(&program),
            Err(_) => Probe::NotFound,
        }
    }

    fn probe_emu(&self) -> Probe<EmuInfo> {
        find_emu(self.emu_env.as_deref(), self.path_var.as_deref())
            .map_or(Probe::NotFound, |program| probe_emu(&program))
    }

    fn set_engine_setting(&self, setting: Option<PathBuf>) {
        if let Ok(mut slot) = self.setting.lock() {
            *slot = setting;
        }
    }
}
