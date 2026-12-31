// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Version compatibility with LoHuWiKa and lohuwika-emu (studio#007). Rules:
//! LoHuWiKa `docs/VERSIONING.md` and `docs/api/VERSION.md` (`check_compat`).

use std::fmt;
use std::sync::Arc;

use crate::probe::{EmuInfo, EngineInfo, Probe, Prober};
use crate::{Error, Version};

/// Program Studio checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Program {
    /// `lohuwika`.
    Engine,
    /// `lohuwika-emu`.
    Emu,
}

impl Program {
    /// Name in messages: `LoHuWiKa engine` or `lohuwika-emu`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Engine => "LoHuWiKa engine",
            Self::Emu => "lohuwika-emu",
        }
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Co-simulation protocol versions `min` to `max` (whole numbers, both included).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtocolRange {
    pub min: u32,
    pub max: u32,
}

impl ProtocolRange {
    /// `None` when `min` is greater than `max`.
    pub const fn new(min: u32, max: u32) -> Option<Self> {
        if min <= max {
            Some(Self { min, max })
        } else {
            None
        }
    }

    /// Both ranges share a version.
    pub const fn overlaps(self, other: Self) -> bool {
        self.min <= other.max && other.min <= self.max
    }
}

impl fmt::Display for ProtocolRange {
    /// `<min>` when `min` equals `max`, else `<min>..<max>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.min == self.max {
            write!(f, "{}", self.min)
        } else {
            write!(f, "{}..{}", self.min, self.max)
        }
    }
}

/// What this Studio supports (R1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Compat {
    /// Engine API `MAJOR.MINOR` Studio was built for.
    pub engine_api: Version,
    /// Co-simulation protocol versions Studio speaks.
    pub emu_protocol: ProtocolRange,
}

impl Compat {
    /// Values of this Studio: engine API 0.1, emu protocol 0 to 0.
    pub const CURRENT: Self = Self {
        engine_api: Version { major: 0, minor: 1 },
        emu_protocol: ProtocolRange { min: 0, max: 0 },
    };

    /// Supported engine API as shown to the user: `0.<MINOR>` at MAJOR 0,
    /// else `<MAJOR>.x`.
    pub fn engine_text(&self) -> String {
        if self.engine_api.major == 0 {
            self.engine_api.to_string()
        } else {
            format!("{}.x", self.engine_api.major)
        }
    }

    /// Supported protocol as shown to the user: `<min>` or `<min>..<max>`.
    pub fn emu_text(&self) -> String {
        self.emu_protocol.to_string()
    }

    /// Same rule as `check_compat` of LoHuWiKa#020: equal MAJOR and found MINOR
    /// at least the supported one; at MAJOR 0 the MINOR must be equal.
    /// `Err(newer)`: `true` when the engine is newer than supported.
    pub fn check_api(&self, found: Version) -> Result<(), bool> {
        let want = self.engine_api;
        let ok = found.major == want.major
            && if want.major == 0 {
                found.minor == want.minor
            } else {
                found.minor >= want.minor
            };
        if ok {
            return Ok(());
        }
        let newer = if found.major == want.major {
            found.minor > want.minor
        } else {
            found.major > want.major
        };
        Err(newer)
    }

    /// Accepted when both ranges share a version. `Err(newer)`: `true` when
    /// lohuwika-emu speaks only newer versions.
    pub const fn check_protocol(&self, found: ProtocolRange) -> Result<(), bool> {
        if found.overlaps(self.emu_protocol) {
            Ok(())
        } else {
            Err(found.min > self.emu_protocol.max)
        }
    }

    /// State of the engine from a probe result.
    pub fn engine_status(&self, probe: Probe<EngineInfo>) -> Status {
        match probe {
            Probe::Found(info) => {
                let found = format!("{} (API {})", info.version, info.api);
                match self.check_api(info.api) {
                    Ok(()) => Status::compatible(Program::Engine, found),
                    Err(newer) => Status {
                        program: Program::Engine,
                        state: CompatState::Incompatible,
                        found: Some(found),
                        supported: format!("engine API {}", self.engine_text()),
                        error: Some(Error::EngineIncompatible {
                            api: info.api,
                            supported: self.engine_text(),
                            newer,
                        }),
                    },
                }
            }
            other => self.not_usable(Program::Engine, other.map(|_| ())),
        }
        .with_supported(format!("engine API {}", self.engine_text()))
    }

    /// State of lohuwika-emu from a probe result.
    pub fn emu_status(&self, probe: Probe<EmuInfo>) -> Status {
        match probe {
            Probe::Found(info) => {
                let found = format!("{} (protocol {})", info.version, info.protocol);
                match self.check_protocol(info.protocol) {
                    Ok(()) => Status::compatible(Program::Emu, found),
                    Err(newer) => Status {
                        program: Program::Emu,
                        state: CompatState::Incompatible,
                        found: Some(found),
                        supported: String::new(),
                        error: Some(Error::EmuIncompatible {
                            protocol: info.protocol.to_string(),
                            supported: self.emu_text(),
                            newer,
                        }),
                    },
                }
            }
            other => self.not_usable(Program::Emu, other.map(|_| ())),
        }
        .with_supported(format!("protocol {}", self.emu_text()))
    }

    fn not_usable(&self, program: Program, probe: Probe<()>) -> Status {
        let (state, error) = match probe {
            Probe::Found(()) | Probe::NotFound => {
                (CompatState::NotFound, Error::ProgramNotFound { program })
            }
            Probe::Unknown(unknown) => (
                CompatState::Unknown,
                Error::VersionUnreadable {
                    program,
                    ended: unknown.ended,
                    reason: unknown.reason,
                    first_line: unknown.first_line,
                },
            ),
        };
        Status {
            program,
            state,
            found: None,
            supported: String::new(),
            error: Some(error),
        }
    }
}

/// Result of the check of one program (R3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompatState {
    Compatible,
    Incompatible,
    NotFound,
    /// The program runs, but its version output cannot be read, or it timed out.
    Unknown,
}

/// State of one program with the texts the GUI shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub program: Program,
    pub state: CompatState,
    /// Found version, e.g. `0.1.0 (API 0.1)`; `None` when not read.
    pub found: Option<String>,
    /// Supported version, e.g. `engine API 0.1` or `protocol 0`.
    pub supported: String,
    /// `STU060` to `STU063`; `None` when `Compatible`.
    pub error: Option<Error>,
}

impl Status {
    fn compatible(program: Program, found: String) -> Self {
        Self {
            program,
            state: CompatState::Compatible,
            found: Some(found),
            supported: String::new(),
            error: None,
        }
    }

    /// Not checked yet: `NotFound` without a message for the engine is wrong,
    /// so this is only a start value before the first check.
    pub fn not_found(program: Program) -> Self {
        Compat::CURRENT.not_usable(program, Probe::NotFound)
    }

    fn with_supported(mut self, supported: String) -> Self {
        self.supported = supported;
        self
    }

    /// Message for the user (R8): the sentence, then ` (STU06x)`. `None` when
    /// `Compatible`.
    pub fn message(&self) -> Option<String> {
        self.error
            .as_ref()
            .map(|error| format!("{error} ({})", error.code()))
    }

    /// Run (engine) or connect (emu) must stay disabled: `Incompatible` or
    /// `Unknown`. A missing program is reported by the start itself.
    pub const fn blocks(&self) -> bool {
        matches!(self.state, CompatState::Incompatible | CompatState::Unknown)
    }

    /// Line of the about box (R7): `<label>: <found>`, or `not connected`
    /// when not found, `version unknown` when the output cannot be read.
    pub fn about_line(&self) -> String {
        let value = match (self.state, &self.found) {
            (CompatState::NotFound, _) => "not connected",
            (_, Some(found)) => found.as_str(),
            (_, None) => "version unknown",
        };
        format!("{}: {value}", self.program)
    }
}

/// Probes the programs and compares them with [`Compat`].
#[derive(Clone)]
pub struct CompatCheck {
    pub compat: Compat,
    prober: Arc<dyn Prober>,
}

impl CompatCheck {
    pub fn new(compat: Compat, prober: Arc<dyn Prober>) -> Self {
        Self { compat, prober }
    }

    /// Starts the engine with `--version --json` now (up to 5 s).
    pub fn engine(&self) -> Status {
        self.compat.engine_status(self.prober.probe_engine())
    }

    /// Starts lohuwika-emu with `--version --json` now (up to 5 s).
    pub fn emu(&self) -> Status {
        self.compat.emu_status(self.prober.probe_emu())
    }

    /// Check before an emu connection (studio#009): one probe, its state and
    /// the error that stops the firmware run: `STU080` not found, `STU081`
    /// no common protocol, `STU063` unreadable version. `None`: compatible.
    pub fn emu_connect(&self) -> (Status, Option<Error>) {
        let probe = self.prober.probe_emu();
        let status = self.compat.emu_status(probe.clone());
        let error = match (status.state, probe) {
            (CompatState::Compatible, _) => None,
            (CompatState::Incompatible, Probe::Found(info)) => Some(Error::EmuProtocol {
                version: info.version,
                protocol: info.protocol.to_string(),
                supported: self.compat.emu_text(),
            }),
            (CompatState::NotFound, _) => Some(Error::EmuNotFound),
            _ => status.error.clone(),
        };
        (status, error)
    }

    /// Both programs at the same time: at most 5 s together.
    pub fn both(&self) -> (Status, Status) {
        std::thread::scope(|scope| {
            let emu = scope.spawn(|| self.emu());
            let engine = self.engine();
            let emu = emu
                .join()
                .unwrap_or_else(|_| Status::not_found(Program::Emu));
            (engine, emu)
        })
    }

    /// The prober, e.g. to change the engine path.
    pub fn prober(&self) -> &Arc<dyn Prober> {
        &self.prober
    }
}
