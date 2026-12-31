// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Firmware co-simulation (studio#009): the firmware setting of a case, the
//! target list of `lohuwika-emu list-targets`, the emu process and the cosim
//! file of LoHuWiKa#057 (LoHuWiKa `docs/api/cosim.md`). Studio starts
//! `lohuwika-emu serve` and `lohuwika run --cosim`; it holds no protocol
//! logic.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use toml_edit::{DocumentMut, Item, Table, value};

use crate::project::PROJECT_FILE;
use crate::{EMU_ENV, Error, find_emu};

/// Table of the firmware settings in `studio-project.toml`, one sub-table
/// per case file name.
pub const FIRMWARE_TABLE: &str = "firmware";

/// Time lohuwika-emu has to print `listening on <address>` (R2).
pub const EMU_START_TIMEOUT: Duration = Duration::from_secs(5);

/// Time lohuwika-emu has to end after the engine (R3); then it is killed.
pub const EMU_END_GRACE: Duration = Duration::from_secs(2);

/// Time limit of `lohuwika-emu list-targets`.
pub const TARGETS_TIMEOUT: Duration = Duration::from_secs(5);

/// `--listen` address: port 0, lohuwika-emu binds a free port and prints it.
pub const LISTEN_ANY: &str = "tcp:127.0.0.1:0";

/// Line lohuwika-emu prints when it waits for the engine.
pub const LISTENING_PREFIX: &str = "listening on ";

/// Endpoint name when the case has no pin map.
pub const DEFAULT_ENDPOINT: &str = "u1";

/// Engine errors after which the CSV holds the samples up to the stop
/// (LoHuWiKa `docs/api/cosim.md`, "Errors"): no reply, endpoint stopped,
/// protocol broken or connection lost.
pub const PARTIAL_CODES: [&str; 3] = ["E1022", "E1023", "E1028"];

/// Firmware setting of one case (R1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseFirmware {
    /// Firmware file for `--firmware` (ELF, Intel HEX or flash image, as the
    /// target needs).
    pub file: PathBuf,
    /// Target id of `lohuwika-emu list-targets`.
    pub target: String,
    /// Pin map: cosim TOML with one `[[endpoint]]`; `None`: no pins.
    pub pins: Option<PathBuf>,
}

impl CaseFirmware {
    /// Relative paths are taken from `project_dir`.
    pub fn resolved(&self, project_dir: &Path) -> Self {
        Self {
            file: project_dir.join(&self.file),
            target: self.target.clone(),
            pins: self.pins.as_ref().map(|pins| project_dir.join(pins)),
        }
    }
}

fn invalid(case: &str, reason: impl Into<String>) -> Error {
    Error::InvalidFirmwareSetting {
        case: case.to_string(),
        reason: reason.into(),
    }
}

/// Firmware setting of `case` (file name in `cases/`) from the project file
/// in `project_dir`. `None`: the case runs without firmware (R4).
pub fn read_case_firmware(project_dir: &Path, case: &str) -> Result<Option<CaseFirmware>, Error> {
    let file = project_dir.join(PROJECT_FILE);
    let text = fs::read_to_string(&file).map_err(|error| invalid(case, error.to_string()))?;
    let table: toml::Table = text
        .parse()
        .map_err(|error: toml::de::Error| invalid(case, error.message().to_string()))?;
    let Some(all) = table.get(FIRMWARE_TABLE) else {
        return Ok(None);
    };
    let all = all
        .as_table()
        .ok_or_else(|| invalid(case, format!("'{FIRMWARE_TABLE}' is not a table")))?;
    let Some(entry) = all.get(case) else {
        return Ok(None);
    };
    let entry = entry
        .as_table()
        .ok_or_else(|| invalid(case, "the entry is not a table"))?;
    if let Some(key) = entry
        .keys()
        .find(|key| !["file", "target", "pins"].contains(&key.as_str()))
    {
        return Err(invalid(case, format!("unknown key '{key}'")));
    }
    let text = |key: &str, required: bool| -> Result<Option<String>, Error> {
        match entry.get(key) {
            None if required => Err(invalid(case, format!("'{key}' is missing"))),
            None => Ok(None),
            Some(item) => match item.as_str() {
                Some(text) if !text.trim().is_empty() => Ok(Some(text.to_string())),
                Some(_) => Err(invalid(case, format!("'{key}' is empty"))),
                None => Err(invalid(case, format!("'{key}' is not a text"))),
            },
        }
    };
    let (Some(file), Some(target)) = (text("file", true)?, text("target", true)?) else {
        return Err(invalid(case, "'file' and 'target' are needed"));
    };
    Ok(Some(CaseFirmware {
        file: PathBuf::from(file),
        target,
        pins: text("pins", false)?.map(PathBuf::from),
    }))
}

/// Writes the firmware setting of `case`; `None` removes it. Other keys and
/// comments of the project file stay.
pub fn write_case_firmware(
    project_dir: &Path,
    case: &str,
    firmware: Option<&CaseFirmware>,
) -> Result<(), Error> {
    let file = project_dir.join(PROJECT_FILE);
    let text = fs::read_to_string(&file).map_err(|error| Error::cannot_write(&file, &error))?;
    let mut doc: DocumentMut =
        text.parse()
            .map_err(|error: toml_edit::TomlError| Error::CannotWrite {
                path: file.clone(),
                reason: error.message().to_string(),
            })?;
    match firmware {
        None => {
            if let Some(all) = doc
                .get_mut(FIRMWARE_TABLE)
                .and_then(Item::as_table_like_mut)
            {
                all.remove(case);
                if all.is_empty() {
                    doc.remove(FIRMWARE_TABLE);
                }
            }
        }
        Some(firmware) => {
            if !doc.get(FIRMWARE_TABLE).is_some_and(Item::is_table) {
                let mut all = Table::new();
                all.set_implicit(true);
                doc[FIRMWARE_TABLE] = Item::Table(all);
            }
            let mut entry = Table::new();
            entry["file"] = value(firmware.file.to_string_lossy().into_owned());
            entry["target"] = value(firmware.target.clone());
            if let Some(pins) = &firmware.pins {
                entry["pins"] = value(pins.to_string_lossy().into_owned());
            }
            doc[FIRMWARE_TABLE][case] = Item::Table(entry);
        }
    }
    let new_text = doc.to_string();
    if new_text == text {
        return Ok(());
    }
    fs::write(&file, new_text).map_err(|error| Error::cannot_write(&file, &error))
}

/// One row of `lohuwika-emu list-targets`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmuTarget {
    /// Column `id`: value for `--target`.
    pub id: String,
    pub name: String,
    pub emulator: String,
    /// `available`, `not built`, `planned`, ...
    pub status: String,
}

/// Rows of the table of `lohuwika-emu list-targets`: header
/// `id name emulator status`, columns at the places of the header words.
pub fn parse_targets(text: &str) -> Result<Vec<EmuTarget>, String> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header = lines.next().ok_or_else(|| "no output".to_string())?;
    let column = |word: &str| {
        header
            .split_whitespace()
            .any(|w| w == word)
            .then(|| header.find(word))
            .flatten()
    };
    let (Some(0), Some(name), Some(emulator), Some(status)) = (
        column("id"),
        column("name"),
        column("emulator"),
        column("status"),
    ) else {
        return Err(format!("unexpected header '{}'", header.trim_end()));
    };
    if !(name < emulator && emulator < status) {
        return Err(format!("unexpected header '{}'", header.trim_end()));
    }
    lines
        .map(|line| {
            let cell = |from: usize, to: Option<usize>| {
                let to = to.unwrap_or(line.len()).min(line.len());
                line.get(from.min(to)..to).unwrap_or("").trim().to_string()
            };
            let id = cell(0, Some(name));
            if id.is_empty() || id.contains(char::is_whitespace) {
                return Err(format!("unexpected line '{}'", line.trim_end()));
            }
            Ok(EmuTarget {
                id,
                name: cell(name, Some(emulator)),
                emulator: cell(emulator, Some(status)),
                status: cell(status, None),
            })
        })
        .collect()
}

/// First line of `text` without the line end, or `fallback` when empty.
fn first_line_or(text: &str, fallback: &str) -> String {
    let line = text.lines().next().unwrap_or("").trim_end();
    if line.is_empty() {
        fallback.to_string()
    } else {
        line.to_string()
    }
}

/// Runs `emu list-targets` (at most [`TARGETS_TIMEOUT`]). `STU080`: not
/// found; `STU084`: it fails or prints no target table.
pub fn list_targets(emu: &Path) -> Result<Vec<EmuTarget>, Error> {
    let output = crate::probe::run_program(emu, &["list-targets"], TARGETS_TIMEOUT)
        .ok_or(Error::EmuNotFound)?;
    let failed = |line: String| Error::TargetsUnreadable { line };
    match output.ended {
        crate::Ended::Exit(Some(0)) => {}
        crate::Ended::TimedOut => {
            return Err(failed(format!(
                "timed out after {} s",
                TARGETS_TIMEOUT.as_secs()
            )));
        }
        _ => return Err(failed(first_line_or(&output.stderr, "no error output"))),
    }
    parse_targets(&output.stdout).map_err(failed)
}

/// Target list of the firmware settings, read on its own thread: the GUI
/// never waits for `list-targets`.
#[derive(Default)]
pub struct TargetList {
    pending: Option<Receiver<Result<Vec<EmuTarget>, Error>>>,
    result: Option<Result<Vec<EmuTarget>, Error>>,
}

impl TargetList {
    /// Starts reading with `emu`; `None`: `STU080` at once.
    pub fn load(&mut self, emu: Option<PathBuf>) {
        let Some(emu) = emu else {
            self.pending = None;
            self.result = Some(Err(Error::EmuNotFound));
            return;
        };
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(list_targets(&emu));
        });
        self.pending = Some(receiver);
        self.result = None;
    }

    /// Takes a finished result; call once per frame.
    pub fn poll(&mut self) {
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok(result) => {
                    self.result = Some(result);
                    self.pending = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.pending = None,
            }
        }
    }

    pub const fn is_loading(&self) -> bool {
        self.pending.is_some()
    }

    /// Targets read; empty while loading and after an error.
    pub fn targets(&self) -> &[EmuTarget] {
        match &self.result {
            Some(Ok(targets)) => targets,
            _ => &[],
        }
    }

    /// `STU080` or `STU084` of the last read.
    pub fn error(&self) -> Option<&Error> {
        match &self.result {
            Some(Err(error)) => Some(error),
            _ => None,
        }
    }
}

/// lohuwika-emu as found from `LOHUWIKA_EMU_BIN`, else `PATH`.
pub fn emu_program() -> Option<PathBuf> {
    find_emu(
        std::env::var_os(EMU_ENV).as_deref(),
        std::env::var_os("PATH").as_deref(),
    )
}

/// Arguments of the emu process (R2, form of `lohuwika-emu --help`).
pub fn serve_args(target: &str, firmware: &Path) -> Vec<OsString> {
    vec![
        "serve".into(),
        "--target".into(),
        target.into(),
        "--firmware".into(),
        firmware.as_os_str().to_owned(),
        "--listen".into(),
        LISTEN_ANY.into(),
    ]
}

/// Cosim file of a run, next to its result: `<result stem>.cosim.toml`.
pub fn cosim_path(result: &Path) -> PathBuf {
    result.with_extension("cosim.toml")
}

/// Events file of a run, next to its result: `<result stem>.events.jsonl`
/// (studio#010 reads it).
pub fn events_path(result: &Path) -> PathBuf {
    result.with_extension("events.jsonl")
}

/// Text of the cosim file: the pin map `pins` (path and text) with
/// `address` and `target` of this run, or one endpoint without pins.
pub fn cosim_toml(
    pins: Option<(&Path, &str)>,
    address: &str,
    target: &str,
) -> Result<String, Error> {
    let Some((path, text)) = pins else {
        let mut doc = DocumentMut::new();
        let mut endpoint = Table::new();
        endpoint["name"] = value(DEFAULT_ENDPOINT);
        endpoint["address"] = value(address);
        endpoint["target"] = value(target);
        let mut endpoints = toml_edit::ArrayOfTables::new();
        endpoints.push(endpoint);
        doc["endpoint"] = Item::ArrayOfTables(endpoints);
        return Ok(doc.to_string());
    };
    let unreadable = |reason: String| Error::PinMapUnreadable {
        path: path.to_path_buf(),
        reason,
    };
    let mut doc: DocumentMut = text
        .parse()
        .map_err(|error: toml_edit::TomlError| unreadable(error.message().to_string()))?;
    let endpoints = doc
        .get_mut("endpoint")
        .and_then(Item::as_array_of_tables_mut)
        .filter(|endpoints| endpoints.len() == 1)
        .ok_or_else(|| unreadable("needs exactly one [[endpoint]]".to_string()))?;
    let Some(endpoint) = endpoints.get_mut(0) else {
        return Err(unreadable("needs exactly one [[endpoint]]".to_string()));
    };
    endpoint["address"] = value(address);
    endpoint["target"] = value(target);
    Ok(doc.to_string())
}

/// Engine line of a firmware stop (R2 errors): the first standard error
/// line with E1022, E1023 or E1028, without the `lohuwika: ` prefix.
pub fn firmware_stop_line(stderr: &str) -> Option<String> {
    stderr
        .lines()
        .find(|line| {
            PARTIAL_CODES
                .iter()
                .any(|code| line.contains(&format!("error {code}")))
        })
        .map(|line| {
            let line = line.trim_end();
            line.strip_prefix("lohuwika: ").unwrap_or(line).to_string()
        })
}

/// State of the emu process before the engine starts.
pub(crate) enum Listen {
    Waiting,
    /// Address the emu listens on.
    Ready(String),
    Failed(Error),
}

/// A running lohuwika-emu. Killed with all its children (QEMU, ...) when
/// dropped.
pub(crate) struct EmuProcess {
    child: Child,
    listening: Receiver<String>,
    stderr: Receiver<String>,
    deadline: Instant,
    reaped: bool,
}

impl EmuProcess {
    /// Starts `emu serve` (R2). `STU080`: program missing; `STU086`: other
    /// start error.
    pub(crate) fn spawn(emu: &Path, target: &str, firmware: &Path) -> Result<Self, Error> {
        let mut command = Command::new(emu);
        command
            .args(serve_args(target, firmware))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // Own process group: a kill reaches the emulator children too.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command.spawn().map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                Error::EmuNotFound
            } else {
                Error::CannotStartEmu {
                    path: emu.to_path_buf(),
                    reason: error.to_string(),
                }
            }
        })?;
        let (listen_tx, listening) = mpsc::channel();
        if let Some(stdout) = child.stdout.take() {
            std::thread::spawn(move || {
                // Read to the end: a full pipe would stop the emulator.
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    if let Some(address) = line.trim_end().strip_prefix(LISTENING_PREFIX) {
                        let _ = listen_tx.send(address.to_string());
                    }
                }
            });
        }
        let (stderr_tx, stderr) = mpsc::channel();
        if let Some(mut pipe) = child.stderr.take() {
            std::thread::spawn(move || {
                let mut bytes = Vec::new();
                let _ = pipe.read_to_end(&mut bytes);
                let _ = stderr_tx.send(String::from_utf8_lossy(&bytes).into_owned());
            });
        }
        Ok(Self {
            child,
            listening,
            stderr,
            deadline: Instant::now() + EMU_START_TIMEOUT,
            reaped: false,
        })
    }

    /// Waits for `listening on`, never blocks. After [`EMU_START_TIMEOUT`]
    /// or an early end: `STU082` with the first standard error line; the
    /// process is gone then.
    pub(crate) fn poll_listen(&mut self) -> Listen {
        if let Ok(address) = self.listening.try_recv() {
            return Listen::Ready(address);
        }
        if !self.exited() && Instant::now() < self.deadline {
            return Listen::Waiting;
        }
        self.kill();
        let stderr = self
            .stderr
            .recv_timeout(Duration::from_millis(500))
            .unwrap_or_default();
        Listen::Failed(Error::EmuNoListen {
            line: first_line_or(&stderr, "no error output"),
        })
    }

    /// The process has ended (and is reaped).
    pub(crate) fn exited(&mut self) -> bool {
        if !self.reaped && !matches!(self.child.try_wait(), Ok(None)) {
            self.reaped = true;
        }
        self.reaped
    }

    /// Ends the process and its children at once.
    pub(crate) fn kill(&mut self) {
        if self.reaped {
            return;
        }
        // Not reaped yet: the id still names this process group.
        #[cfg(unix)]
        let _ = Command::new("kill")
            .args(["-s", "KILL", "--", &format!("-{}", self.child.id())])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.reaped = true;
    }
}

impl Drop for EmuProcess {
    fn drop(&mut self) {
        self.kill();
    }
}
