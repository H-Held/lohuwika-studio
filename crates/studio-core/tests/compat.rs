// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

//! Version compatibility rules and messages (studio#007, eval C1, C2, C9,
//! C14, C16, C18). No processes: probe results are given.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use studio_core::{
    Compat, CompatCheck, CompatState, EmuInfo, Ended, EngineInfo, Error, Probe, Prober, Program,
    ProtocolRange, RunControl, RunEvent, RunHandle, RunRequest, Runner, Status, Unknown, Version,
};

fn compat(major: u32, minor: u32) -> Compat {
    Compat {
        engine_api: Version { major, minor },
        ..Compat::CURRENT
    }
}

fn engine(version: &str, major: u32, minor: u32) -> Probe<EngineInfo> {
    Probe::Found(EngineInfo {
        version: version.to_string(),
        api: Version { major, minor },
    })
}

fn emu(min: u32, max: u32) -> Probe<EmuInfo> {
    Probe::Found(EmuInfo {
        version: "0.0.0".to_string(),
        protocol: ProtocolRange::new(min, max).unwrap(),
    })
}

fn state(compat: Compat, major: u32, minor: u32) -> CompatState {
    compat.engine_status(engine("9.9.9", major, minor)).state
}

#[test]
fn accepts_same_major_and_newer_minor() {
    assert_eq!(state(compat(1, 0), 1, 0), CompatState::Compatible);
    assert_eq!(state(compat(1, 0), 1, 7), CompatState::Compatible);
    assert_eq!(state(compat(0, 1), 0, 1), CompatState::Compatible);
    assert_eq!(
        Compat::CURRENT.emu_status(emu(0, 0)).state,
        CompatState::Compatible
    );
}

#[test]
fn accepts_overlapping_protocol_ranges() {
    let wide = Compat {
        emu_protocol: ProtocolRange::new(1, 3).unwrap(),
        ..Compat::CURRENT
    };
    for (min, max) in [(0, 1), (3, 5), (2, 2), (0, 9)] {
        assert_eq!(
            wide.emu_status(emu(min, max)).state,
            CompatState::Compatible,
            "{min}..{max}"
        );
    }
}

#[test]
fn accepts_current_values() {
    assert_eq!(Compat::CURRENT.engine_api, Version { major: 0, minor: 1 });
    assert_eq!(
        Compat::CURRENT.emu_protocol,
        ProtocolRange { min: 0, max: 0 }
    );
    assert_eq!(Compat::CURRENT.engine_text(), "0.1");
    assert_eq!(Compat::CURRENT.emu_text(), "0");
}

#[test]
fn rejects_other_major_or_older_minor() {
    assert_eq!(state(compat(1, 0), 2, 0), CompatState::Incompatible);
    assert_eq!(state(compat(1, 0), 0, 9), CompatState::Incompatible);
    assert_eq!(state(compat(1, 3), 1, 2), CompatState::Incompatible);
}

#[test]
fn rejects_other_minor_at_major_0() {
    for (major, minor) in [(0, 2), (1, 0), (0, 0)] {
        let status = compat(0, 1).engine_status(engine("0.2.0", major, minor));
        assert_eq!(status.state, CompatState::Incompatible);
        assert!(
            status
                .message()
                .unwrap()
                .contains("Studio supports engine API 0.1."),
            "{major}.{minor}"
        );
        assert!(status.blocks());
    }
}

#[test]
fn rejects_with_exact_engine_text_newer_and_older() {
    let newer = compat(0, 1).engine_status(engine("0.2.0", 0, 2));
    assert_eq!(
        newer.message().unwrap(),
        "LoHuWiKa engine 0.2 is not compatible with this LoHuWiKa Studio. Studio supports \
         engine API 0.1. Please install a matching LoHuWiKa or update LoHuWiKa Studio. (STU060)"
    );
    assert_eq!(newer.found.as_deref(), Some("0.2.0 (API 0.2)"));
    assert_eq!(newer.supported, "engine API 0.1");
    let older = compat(1, 0).engine_status(engine("0.9.0", 0, 9));
    assert_eq!(
        older.message().unwrap(),
        "LoHuWiKa engine 0.9 is not compatible with this LoHuWiKa Studio. Studio supports \
         engine API 1.x. Please update LoHuWiKa or install a matching LoHuWiKa Studio. (STU060)"
    );
    assert!(!older.message().unwrap().contains("update LoHuWiKa Studio"));
    assert_eq!(older.error.unwrap().code(), "STU060");
}

#[test]
fn rejects_with_exact_emu_text() {
    let newer = Compat::CURRENT.emu_status(emu(1, 1));
    assert_eq!(newer.state, CompatState::Incompatible);
    assert_eq!(
        newer.message().unwrap(),
        "lohuwika-emu 1 is not compatible with this LoHuWiKa Studio. Studio supports protocol 0. \
         Please install a matching lohuwika-emu or update LoHuWiKa Studio. (STU061)"
    );
    assert_eq!(newer.found.as_deref(), Some("0.0.0 (protocol 1)"));
    assert_eq!(newer.supported, "protocol 0");
    let high = Compat {
        emu_protocol: ProtocolRange::new(2, 4).unwrap(),
        ..Compat::CURRENT
    };
    let older = high.emu_status(emu(0, 1));
    assert_eq!(
        older.message().unwrap(),
        "lohuwika-emu 0..1 is not compatible with this LoHuWiKa Studio. Studio supports \
         protocol 2..4. Please update lohuwika-emu or install a matching LoHuWiKa Studio. (STU061)"
    );
    assert!(older.blocks());
}

#[test]
fn rejects_reversed_protocol_range() {
    assert_eq!(ProtocolRange::new(2, 1), None);
    assert_eq!(
        ProtocolRange::new(1, 1),
        Some(ProtocolRange { min: 1, max: 1 })
    );
}

#[test]
fn not_found_exact_texts() {
    let engine = Compat::CURRENT.engine_status(Probe::NotFound);
    assert_eq!(engine.state, CompatState::NotFound);
    assert_eq!(
        engine.message().unwrap(),
        "LoHuWiKa engine not found. Set its path in Settings. (STU062)"
    );
    let emu = Compat::CURRENT.emu_status(Probe::NotFound);
    assert_eq!(emu.state, CompatState::NotFound);
    assert_eq!(
        emu.message().unwrap(),
        "lohuwika-emu not found. Firmware simulation is not available; circuit simulation still \
         works. (STU062)"
    );
    assert!(!emu.blocks());
    assert_eq!(emu.found, None);
}

/// Probes with fixed answers; counts engine probes.
struct Fixed {
    engine: Probe<EngineInfo>,
    emu: Probe<EmuInfo>,
}

impl Prober for Fixed {
    fn probe_engine(&self) -> Probe<EngineInfo> {
        self.engine.clone()
    }
    fn probe_emu(&self) -> Probe<EmuInfo> {
        self.emu.clone()
    }
}

/// Runner that only records starts.
struct Recorder(Arc<Mutex<Vec<PathBuf>>>);

impl Runner for Recorder {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        self.0.lock().unwrap().push(request.case.clone());
        Ok(RunHandle {
            case: request.case,
            result: request.results_dir.join("r.csv"),
        })
    }
    fn stop(&mut self) {}
    fn poll(&mut self) -> RunEvent {
        RunEvent::Running
    }
}

#[test]
fn not_found_emu_does_not_disable_circuit_runs() {
    let check = CompatCheck::new(
        Compat::CURRENT,
        Arc::new(Fixed {
            engine: engine("0.1.0", 0, 1),
            emu: Probe::NotFound,
        }),
    );
    let (engine_status, emu_status) = check.both();
    assert_eq!(engine_status.state, CompatState::Compatible);
    assert_eq!(emu_status.state, CompatState::NotFound);
    let starts = Arc::default();
    let mut run = RunControl::new(Box::new(Recorder(Arc::clone(&starts)))).with_check(check);
    run.run(Path::new("a.cir"), Path::new("results"));
    assert_eq!(*starts.lock().unwrap(), [PathBuf::from("a.cir")]);
    assert_eq!(run.error(), None);
}

#[test]
fn not_found_engine_leaves_the_start_error_to_the_runner() {
    let check = CompatCheck::new(
        Compat::CURRENT,
        Arc::new(Fixed {
            engine: Probe::NotFound,
            emu: Probe::NotFound,
        }),
    );
    let starts = Arc::default();
    let mut run = RunControl::new(Box::new(Recorder(Arc::clone(&starts)))).with_check(check);
    run.run(Path::new("a.cir"), Path::new("results"));
    // The runner reports STU030 itself; the check does not block.
    assert_eq!(starts.lock().unwrap().len(), 1);
    assert_eq!(run.engine_status().unwrap().state, CompatState::NotFound);
}

fn unknown<T>(ended: Ended, reason: Option<&str>) -> Probe<T> {
    Probe::Unknown(Unknown {
        ended,
        reason: reason.map(str::to_string),
        first_line: "hello".to_string(),
    })
}

fn all_messages() -> Vec<Status> {
    vec![
        compat(1, 0).engine_status(engine("2.0.0", 2, 0)),
        compat(1, 0).engine_status(engine("0.9.0", 0, 9)),
        Compat::CURRENT.emu_status(emu(1, 1)),
        Compat::CURRENT.engine_status(Probe::NotFound),
        Compat::CURRENT.emu_status(Probe::NotFound),
        Compat::CURRENT.engine_status(unknown(Ended::TimedOut, None)),
        Compat::CURRENT.emu_status(unknown(Ended::Exit(Some(2)), Some("x"))),
        Compat::CURRENT.engine_status(unknown(Ended::Exit(None), Some("x"))),
        Compat::CURRENT.engine_status(unknown(Ended::NotStarted, Some("x"))),
    ]
}

#[test]
fn messages_are_sentences() {
    for status in all_messages() {
        let message = status.message().unwrap();
        let code = status.error.as_ref().unwrap().code();
        assert!(code.starts_with("STU06"), "{message}");
        assert!(message.ends_with(&format!(". ({code})")), "{message}");
        let text = message.strip_suffix(&format!(" ({code})")).unwrap();
        assert_ne!(text.trim(), code);
        assert!(text.split_whitespace().count() >= 5, "{message}");
        assert!(text.starts_with(char::is_alphabetic), "{message}");
        assert!(!text.contains("STU06"), "{message}");
    }
}

#[test]
fn messages_are_none_when_compatible() {
    let status = Compat::CURRENT.engine_status(engine("0.1.0", 0, 1));
    assert_eq!(status.message(), None);
    assert!(!status.blocks());
}

#[test]
fn found_no_error() {
    let check = CompatCheck::new(
        Compat::CURRENT,
        Arc::new(Fixed {
            engine: engine("0.1.0-dev", 0, 1),
            emu: emu(0, 0),
        }),
    );
    let (engine, emu) = check.both();
    for status in [&engine, &emu] {
        assert_eq!(status.state, CompatState::Compatible);
        assert_eq!(status.error, None);
        assert_eq!(status.message(), None);
    }
    assert_eq!(engine.found.as_deref(), Some("0.1.0-dev (API 0.1)"));
    assert_eq!(emu.found.as_deref(), Some("0.0.0 (protocol 0)"));
    assert_eq!(engine.program, Program::Engine);
    assert_eq!(emu.program, Program::Emu);
}

#[test]
fn message_format_engine_2_0_with_supported_1_0() {
    let status = compat(1, 0).engine_status(engine("2.0.0", 2, 0));
    assert_eq!(
        status.message().unwrap(),
        format!(
            "{} (STU060)",
            "LoHuWiKa engine 2.0 is not compatible with this LoHuWiKa Studio. Studio supports \
             engine API 1.x. Please install a matching LoHuWiKa or update LoHuWiKa Studio."
        )
    );
}

#[test]
fn message_format_unknown() {
    let status = Compat::CURRENT.engine_status(Probe::Unknown(Unknown {
        ended: Ended::TimedOut,
        reason: None,
        first_line: String::new(),
    }));
    assert_eq!(status.state, CompatState::Unknown);
    assert!(status.blocks());
    assert_eq!(
        status.message().unwrap(),
        "LoHuWiKa engine gave no readable version: timed out after 5 s. First output line: \"\". \
         (STU063)"
    );
}
