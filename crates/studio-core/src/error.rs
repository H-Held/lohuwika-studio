// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use std::fmt;
use std::path::{Path, PathBuf};

use crate::probe::Ended;
use crate::{Action, Program, Version};

/// Errors with stable codes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidVersion {
        text: String,
    },
    UnsupportedMajor {
        version: Version,
        supported: u32,
    },
    ActionNotAvailable {
        action: Action,
    },
    Start {
        reason: String,
    },
    // Library browser and part editor (studio#018): STU180 to STU189.
    LibraryNotFound {
        path: PathBuf,
    },
    LibcheckNotFound,
    CannotSave {
        path: PathBuf,
        reason: String,
    },
    LibcheckFailed {
        reason: String,
    },
    CannotReadPart {
        path: PathBuf,
        reason: String,
    },
    InvalidPartId {
        id: String,
    },
    PartIdTaken {
        id: String,
    },
    CannotImport {
        path: PathBuf,
        reason: String,
    },
    CannotReadCurve {
        path: PathBuf,
        reason: String,
    },
    InvalidProjectName {
        name: String,
    },
    ProjectFolderNotEmpty {
        path: PathBuf,
    },
    NotAProject {
        path: PathBuf,
        reason: Option<String>,
    },
    UnsupportedProjectFormat {
        version: Version,
        supported: u32,
    },
    CannotWrite {
        path: PathBuf,
        reason: String,
    },
    EngineNotFound {
        program: String,
    },
    RunFailed {
        line: String,
    },
    RunActive,
    CannotStartEngine {
        path: PathBuf,
        reason: String,
    },
    CaseNotFound {
        path: PathBuf,
    },
    // Import buttons (studio#003): STU020 to STU024.
    ImportUnsupported {
        path: PathBuf,
        extension: String,
        button: String,
    },
    ImportInvalid {
        path: PathBuf,
        kind: String,
        reason: String,
    },
    ImportTooLarge {
        path: PathBuf,
    },
    ImportUnreadable {
        path: PathBuf,
        reason: String,
    },
    ImportNeedsProject,
    // Waveform viewer (studio#008): STU070 to STU073.
    ResultUnreadable {
        path: PathBuf,
        reason: String,
    },
    ResultNotANumber {
        path: PathBuf,
        line: usize,
        text: String,
    },
    CannotWritePng {
        path: PathBuf,
        reason: String,
    },
    ResultColumns {
        path: PathBuf,
        line: usize,
        expected: usize,
        found: usize,
    },
    // Netlist editor (studio#015): STU130 to STU139.
    CaseChangedOnDisk {
        path: PathBuf,
    },
    CannotSaveCase {
        path: PathBuf,
        reason: String,
    },
    CannotReadCase {
        path: PathBuf,
        reason: String,
    },
    // Check results (studio#014): STU120 to STU129.
    ReportUnreadable {
        path: PathBuf,
        reason: String,
    },
    ReportVersion {
        version: String,
    },
    // Test runner (studio#019): STU190 to STU199.
    TestsUnreadable {
        path: PathBuf,
        reason: String,
    },
    TestOutputUnreadable {
        reason: String,
    },
    TestReportVersion {
        version: String,
    },
    // Live progress (studio#005): STU040.
    ProgressUnsupported,
    // CPU core setting (studio#006): STU050 to STU051.
    ThreadsUnsupported,
    InvalidThreads {
        value: String,
    },
    // Report view (studio#021): STU210 to STU219.
    ReportCommandMissing {
        version: String,
    },
    ReportFailed {
        line: String,
    },
    ReportSelectionUnreadable {
        path: PathBuf,
        reason: String,
    },
    // Device and stimulus editor (studio#020): STU200 to STU209.
    ProjectFileSyntax {
        path: PathBuf,
        line: usize,
        col: usize,
        reason: String,
    },
    ProjectFileUnreadable {
        path: PathBuf,
        reason: String,
    },
    ProjectCheckFailed {
        reason: String,
    },
    ProjectCheckVersion {
        version: String,
    },
    CannotSaveProjectFile {
        path: PathBuf,
        reason: String,
    },
    ProjectFileChanged {
        path: PathBuf,
    },
    ProjectFileForm {
        key: String,
    },
    NoProjectFile {
        dir: PathBuf,
    },
    // Live Monte Carlo view (studio#022): STU220 to STU229.
    LiveEnded {
        reason: String,
    },
    LiveVersion {
        /// `live_version` of the `hello` line as JSON text.
        version: String,
    },
    LiveConnect {
        port: u16,
        reason: String,
    },
    // Live edit (studio#012): STU110 to STU119.
    LiveSession {
        /// Message of the session, with its E-code.
        text: String,
    },
    LiveSessionEnded {
        /// `None`: ended by a signal.
        code: Option<i32>,
    },
    // Version compatibility (studio#007): STU060 to STU063.
    EngineIncompatible {
        api: Version,
        /// Supported API as shown: `0.<MINOR>` or `<MAJOR>.x`.
        supported: String,
        /// The engine is newer than this Studio supports.
        newer: bool,
    },
    EmuIncompatible {
        /// Found protocol range as shown: `<min>` or `<min>..<max>`.
        protocol: String,
        supported: String,
        newer: bool,
    },
    ProgramNotFound {
        program: Program,
    },
    VersionUnreadable {
        program: Program,
        ended: Ended,
        reason: Option<String>,
        first_line: String,
    },
    // Firmware co-simulation (studio#009): STU080 to STU087.
    EmuNotFound,
    EmuProtocol {
        /// Found version, e.g. `0.0.0`.
        version: String,
        /// Found protocol range as shown: `<min>` or `<min>..<max>`.
        protocol: String,
        /// Supported protocol as shown.
        supported: String,
    },
    EmuNoListen {
        line: String,
    },
    FirmwareStopped {
        line: String,
    },
    TargetsUnreadable {
        line: String,
    },
    InvalidFirmwareSetting {
        case: String,
        reason: String,
    },
    CannotStartEmu {
        path: PathBuf,
        reason: String,
    },
    PinMapUnreadable {
        path: PathBuf,
        reason: String,
    },
    // Pin and UART view (studio#010): STU090 to STU092.
    NoPinEvents {
        path: PathBuf,
    },
    BadEventLine {
        path: PathBuf,
        line: usize,
        reason: String,
    },
    EventsUnreadable {
        path: PathBuf,
        reason: String,
    },
    // Examples of LoHuWiKa (studio#011): STU100 to STU102.
    ExamplesNotFound {
        path: PathBuf,
    },
    ExampleFirmwareMissing {
        file: PathBuf,
    },
    ExampleUnreadable {
        path: PathBuf,
        reason: String,
    },
}

impl Error {
    /// `STU014` for `path` with the text of an I/O error.
    pub(crate) fn cannot_write(path: &Path, error: &std::io::Error) -> Self {
        Self::CannotWrite {
            path: path.to_path_buf(),
            reason: error.to_string(),
        }
    }

    /// Stable error code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidVersion { .. } => "STU001",
            Self::UnsupportedMajor { .. } => "STU002",
            Self::ActionNotAvailable { .. } => "STU003",
            Self::Start { .. } => "STU004",
            Self::LibraryNotFound { .. } => "STU180",
            Self::LibcheckNotFound => "STU181",
            Self::CannotSave { .. } => "STU182",
            Self::LibcheckFailed { .. } => "STU183",
            Self::CannotReadPart { .. } => "STU184",
            Self::InvalidPartId { .. } => "STU185",
            Self::PartIdTaken { .. } => "STU186",
            Self::CannotImport { .. } => "STU187",
            Self::CannotReadCurve { .. } => "STU188",
            Self::InvalidProjectName { .. } => "STU010",
            Self::ProjectFolderNotEmpty { .. } => "STU011",
            Self::NotAProject { .. } => "STU012",
            Self::UnsupportedProjectFormat { .. } => "STU013",
            Self::CannotWrite { .. } => "STU014",
            Self::EngineNotFound { .. } => "STU030",
            Self::RunFailed { .. } => "STU031",
            Self::RunActive => "STU032",
            Self::CannotStartEngine { .. } => "STU033",
            Self::CaseNotFound { .. } => "STU034",
            Self::ImportUnsupported { .. } => "STU020",
            Self::ImportInvalid { .. } => "STU021",
            Self::ImportTooLarge { .. } => "STU022",
            Self::ImportUnreadable { .. } => "STU023",
            Self::ImportNeedsProject => "STU024",
            Self::ResultUnreadable { .. } => "STU070",
            Self::ResultNotANumber { .. } => "STU071",
            Self::CannotWritePng { .. } => "STU072",
            Self::ResultColumns { .. } => "STU073",
            Self::CaseChangedOnDisk { .. } => "STU130",
            Self::CannotSaveCase { .. } => "STU131",
            Self::CannotReadCase { .. } => "STU132",
            Self::ReportUnreadable { .. } => "STU120",
            Self::ReportVersion { .. } => "STU121",
            Self::TestsUnreadable { .. } => "STU190",
            Self::TestOutputUnreadable { .. } => "STU191",
            Self::TestReportVersion { .. } => "STU192",
            Self::ProgressUnsupported => "STU040",
            Self::ThreadsUnsupported => "STU050",
            Self::InvalidThreads { .. } => "STU051",
            Self::ReportCommandMissing { .. } => "STU210",
            Self::ReportFailed { .. } => "STU211",
            Self::ReportSelectionUnreadable { .. } => "STU212",
            Self::ProjectFileSyntax { .. } => "STU200",
            Self::ProjectFileUnreadable { .. } => "STU201",
            Self::ProjectCheckFailed { .. } => "STU202",
            Self::ProjectCheckVersion { .. } => "STU203",
            Self::CannotSaveProjectFile { .. } => "STU204",
            Self::ProjectFileChanged { .. } => "STU205",
            Self::ProjectFileForm { .. } => "STU206",
            Self::NoProjectFile { .. } => "STU207",
            Self::LiveEnded { .. } => "STU220",
            Self::LiveVersion { .. } => "STU221",
            Self::LiveConnect { .. } => "STU222",
            Self::LiveSession { .. } => "STU110",
            Self::LiveSessionEnded { .. } => "STU111",
            Self::EngineIncompatible { .. } => "STU060",
            Self::EmuIncompatible { .. } => "STU061",
            Self::ProgramNotFound { .. } => "STU062",
            Self::VersionUnreadable { .. } => "STU063",
            Self::EmuNotFound => "STU080",
            Self::EmuProtocol { .. } => "STU081",
            Self::EmuNoListen { .. } => "STU082",
            Self::FirmwareStopped { .. } => "STU083",
            Self::TargetsUnreadable { .. } => "STU084",
            Self::InvalidFirmwareSetting { .. } => "STU085",
            Self::CannotStartEmu { .. } => "STU086",
            Self::PinMapUnreadable { .. } => "STU087",
            Self::NoPinEvents { .. } => "STU090",
            Self::BadEventLine { .. } => "STU091",
            Self::EventsUnreadable { .. } => "STU092",
            Self::ExamplesNotFound { .. } => "STU100",
            Self::ExampleFirmwareMissing { .. } => "STU101",
            Self::ExampleUnreadable { .. } => "STU102",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVersion { text } => {
                write!(f, "invalid version '{text}', expected MAJOR.MINOR")
            }
            Self::UnsupportedMajor { version, supported } => write!(
                f,
                "version {version} is not supported, supported versions are {supported}.x"
            ),
            Self::ActionNotAvailable { action } => {
                write!(f, "action '{action}' is not available")
            }
            Self::Start { reason } => write!(f, "cannot start: {reason}"),
            Self::LibraryNotFound { path } => {
                write!(f, "library folder not found: {}", path.display())
            }
            Self::LibcheckNotFound => {
                f.write_str("lohuwika-libcheck not found; set lohuwika_path in File > Settings")
            }
            Self::CannotSave { path, reason } => {
                write!(f, "cannot save '{}': {reason}", path.display())
            }
            Self::LibcheckFailed { reason } => write!(f, "lohuwika-libcheck failed: {reason}"),
            Self::CannotReadPart { path, reason } => {
                write!(f, "cannot read part '{}': {reason}", path.display())
            }
            Self::InvalidPartId { id } => write!(
                f,
                "invalid part id '{id}': use a lowercase letter, then lowercase letters, digits or '_'"
            ),
            Self::PartIdTaken { id } => write!(f, "part id '{id}' is already in the library"),
            Self::CannotImport { path, reason } => {
                write!(f, "cannot import '{}': {reason}", path.display())
            }
            Self::CannotReadCurve { path, reason } => {
                write!(f, "cannot read curve '{}': {reason}", path.display())
            }
            Self::InvalidProjectName { name } => write!(
                f,
                "invalid project name '{name}': use 1 to 64 letters, digits, '-', '_' or space"
            ),
            Self::ProjectFolderNotEmpty { path } => write!(
                f,
                "cannot create project: '{}' is not empty",
                path.display()
            ),
            Self::NotAProject { path, reason } => {
                write!(
                    f,
                    "'{}' is not an LoHuWiKa Studio project (studio-project.toml missing)",
                    path.display()
                )?;
                match reason {
                    Some(reason) => write!(f, " : {reason}"),
                    None => Ok(()),
                }
            }
            Self::UnsupportedProjectFormat { version, supported } => write!(
                f,
                "project format {version} is not supported, supported formats are {supported}.x"
            ),
            Self::CannotWrite { path, reason } => {
                write!(f, "cannot write '{}': {reason}", path.display())
            }
            Self::EngineNotFound { program } => write!(
                f,
                "cannot find the LoHuWiKa engine program '{program}'. Set its path in Settings or the environment variable LOHUWIKA_BIN"
            ),
            Self::RunFailed { line } => write!(f, "simulation failed: {line}"),
            Self::RunActive => f.write_str("a simulation is already running"),
            Self::CannotStartEngine { path, reason } => {
                write!(f, "cannot start '{}': {reason}", path.display())
            }
            Self::CaseNotFound { path } => write!(f, "case '{}' not found", path.display()),
            Self::ImportUnsupported {
                path,
                extension,
                button,
            } => write!(
                f,
                "cannot import '{}': unsupported file type '{extension}' for {button}",
                path.display()
            ),
            Self::ImportInvalid { path, kind, reason } => write!(
                f,
                "cannot import '{}': not a valid {kind} file ({reason})",
                path.display()
            ),
            Self::ImportTooLarge { path } => write!(
                f,
                "cannot import '{}': file is larger than 256 MiB",
                path.display()
            ),
            Self::ImportUnreadable { path, reason } => {
                write!(
                    f,
                    "cannot import '{}': cannot read: {reason}",
                    path.display()
                )
            }
            Self::ImportNeedsProject => {
                f.write_str("cannot import: open or create a project first")
            }
            Self::ResultUnreadable { path, reason } => {
                write!(f, "result {} cannot be read: {reason}", path.display())
            }
            Self::ResultNotANumber { path, line, text } => write!(
                f,
                "result {} line {line}: not a number '{text}'",
                path.display()
            ),
            Self::CannotWritePng { path, reason } => {
                write!(f, "cannot write {}: {reason}", path.display())
            }
            Self::ResultColumns {
                path,
                line,
                expected,
                found,
            } => write!(
                f,
                "result {} line {line}: expected {expected} values, found {found}",
                path.display()
            ),
            Self::CaseChangedOnDisk { path } => write!(
                f,
                "{} changed on disk. Reload or keep your version?",
                path.display()
            ),
            Self::CannotSaveCase { path, reason } => {
                write!(f, "cannot save {}: {reason}", path.display())
            }
            Self::CannotReadCase { path, reason } => {
                write!(f, "cannot read {}: {reason}", path.display())
            }
            Self::ReportUnreadable { path, reason } => write!(
                f,
                "check report {} cannot be read: {reason}",
                path.display()
            ),
            Self::ReportVersion { version } => {
                write!(f, "check report version {version} not supported")
            }
            Self::TestsUnreadable { path, reason } => {
                write!(f, "cannot read tests in {}: {reason}", path.display())
            }
            Self::TestOutputUnreadable { reason } => {
                write!(f, "output of lohuwika test cannot be read: {reason}")
            }
            Self::TestReportVersion { version } => {
                write!(f, "test report version {version} not supported")
            }
            Self::ProgressUnsupported => f.write_str(
                "this LoHuWiKa engine does not support progress output. Update LoHuWiKa to a version that supports --progress=json",
            ),
            Self::ThreadsUnsupported => f.write_str(
                "this LoHuWiKa engine does not support --threads. Update LoHuWiKa to a version with core control",
            ),
            Self::InvalidThreads { value } => write!(
                f,
                "invalid threads value '{value}' in studio-project.toml: use \"auto\" or a whole number from 1"
            ),
            Self::ReportCommandMissing { version } => write!(
                f,
                "lohuwika {version} has no report command; need LoHuWiKa with ticket 096"
            ),
            Self::ReportFailed { line } => write!(f, "lohuwika report failed: {line}"),
            Self::ReportSelectionUnreadable { path, reason } => write!(
                f,
                "cannot read the report selection in {}: {reason}",
                path.display()
            ),
            Self::ProjectFileSyntax {
                path,
                line,
                col,
                reason,
            } => write!(f, "cannot read '{}': {line}:{col}: {reason}", path.display()),
            Self::ProjectFileUnreadable { path, reason } => {
                write!(f, "cannot read '{}': {reason}", path.display())
            }
            Self::ProjectCheckFailed { reason } => {
                write!(f, "lohuwika check-project failed: {reason}")
            }
            Self::ProjectCheckVersion { version } => write!(
                f,
                "project check version '{version}' is not supported; Studio reads 1.x"
            ),
            Self::CannotSaveProjectFile { path, reason } => {
                write!(f, "cannot save '{}': {reason}", path.display())
            }
            Self::ProjectFileChanged { path } => write!(
                f,
                "'{}' changed on disk since it was read; reload it first",
                path.display()
            ),
            Self::ProjectFileForm { key } => write!(
                f,
                "'{key}' has a form the editor does not change; edit it in the file"
            ),
            Self::NoProjectFile { dir } => write!(
                f,
                "no project file (*.lohuwika.toml) in '{}'",
                dir.display()
            ),
            Self::LiveEnded { reason } => write!(f, "live stream ended: {reason}"),
            Self::LiveVersion { version } => write!(
                f,
                "live stream version {version} not supported (need {})",
                crate::LIVE_VERSION
            ),
            Self::LiveConnect { port, reason } => write!(
                f,
                "cannot connect to the live stream on port {port}: {reason}"
            ),
            Self::LiveSession { text } => write!(f, "live session error: {text}"),
            Self::LiveSessionEnded { code: Some(code) } => {
                write!(f, "live session ended (exit {code})")
            }
            Self::LiveSessionEnded { code: None } => f.write_str("live session ended (no exit code)"),
            Self::EngineIncompatible {
                api,
                supported,
                newer,
            } => {
                write!(
                    f,
                    "LoHuWiKa engine {api} is not compatible with this LoHuWiKa Studio. Studio supports engine API {supported}. "
                )?;
                f.write_str(if *newer {
                    "Please install a matching LoHuWiKa or update LoHuWiKa Studio."
                } else {
                    "Please update LoHuWiKa or install a matching LoHuWiKa Studio."
                })
            }
            Self::EmuIncompatible {
                protocol,
                supported,
                newer,
            } => {
                write!(
                    f,
                    "lohuwika-emu {protocol} is not compatible with this LoHuWiKa Studio. Studio supports protocol {supported}. "
                )?;
                f.write_str(if *newer {
                    "Please install a matching lohuwika-emu or update LoHuWiKa Studio."
                } else {
                    "Please update lohuwika-emu or install a matching LoHuWiKa Studio."
                })
            }
            Self::ProgramNotFound { program } => match program {
                Program::Engine => f.write_str("LoHuWiKa engine not found. Set its path in Settings."),
                Program::Emu => f.write_str(
                    "lohuwika-emu not found. Firmware simulation is not available; circuit simulation still works.",
                ),
            },
            Self::VersionUnreadable {
                program,
                ended,
                reason,
                first_line,
            } => {
                let ended = match ended {
                    Ended::Exit(Some(code)) => format!("exit code {code}"),
                    Ended::Exit(None) => "ended without exit code".to_string(),
                    Ended::TimedOut => {
                        format!("timed out after {} s", crate::PROBE_TIMEOUT.as_secs())
                    }
                    Ended::NotStarted => "not started".to_string(),
                };
                match reason {
                    Some(reason) => write!(f, "{program} gave no readable version: {reason}, {ended}.")?,
                    None => write!(f, "{program} gave no readable version: {ended}.")?,
                }
                write!(f, " First output line: \"{first_line}\".")
            }
            Self::EmuNotFound => f.write_str(
                "lohuwika-emu not found. Firmware simulation is not available; circuit simulation still works.",
            ),
            Self::EmuProtocol {
                version,
                protocol,
                supported,
            } => write!(
                f,
                "lohuwika-emu {version} uses protocol {protocol}; this Studio needs {supported}.x."
            ),
            Self::EmuNoListen { line } => {
                write!(f, "lohuwika-emu did not start within 5 s: {line}")
            }
            Self::FirmwareStopped { line } => write!(f, "firmware simulation stopped: {line}"),
            Self::TargetsUnreadable { line } => write!(f, "cannot read targets: {line}"),
            Self::InvalidFirmwareSetting { case, reason } => write!(
                f,
                "invalid firmware setting of case '{case}' in studio-project.toml: {reason}"
            ),
            Self::CannotStartEmu { path, reason } => {
                write!(f, "cannot start lohuwika-emu '{}': {reason}", path.display())
            }
            Self::PinMapUnreadable { path, reason } => {
                write!(f, "cannot read pin map '{}': {reason}", path.display())
            }
            Self::NoPinEvents { path } => write!(
                f,
                "no pin events for this run (file {} missing)",
                path.display()
            ),
            Self::BadEventLine { path, line, reason } => {
                write!(f, "events {} line {line}: {reason}", path.display())
            }
            Self::EventsUnreadable { path, reason } => {
                write!(f, "events {} cannot be read: {reason}", path.display())
            }
            Self::ExamplesNotFound { path } => write!(
                f,
                "examples not found next to lohuwika ({})",
                path.display()
            ),
            Self::ExampleFirmwareMissing { file } => write!(
                f,
                "example firmware {} not found; install lohuwika-emu with examples",
                file.display()
            ),
            Self::ExampleUnreadable { path, reason } => {
                write!(f, "example {} cannot be read: {reason}", path.display())
            }
        }
    }
}

impl std::error::Error for Error {}
