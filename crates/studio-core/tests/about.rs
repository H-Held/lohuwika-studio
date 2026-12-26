// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

// TC-007-1 (docs/TEST_CHANGES.md): `about_lines` takes the probe states
// (studio#007 R7) and has an emu line. The old expectation "LoHuWiKa engine:
// not connected" stays exact for state `NotFound`.

use studio_core::{
    Compat, EmuInfo, EngineInfo, Probe, Program, ProtocolRange, Status, Version, about_lines,
};

fn not_found() -> (Status, Status) {
    (
        Status::not_found(Program::Engine),
        Status::not_found(Program::Emu),
    )
}

#[test]
fn shows_studio_version_and_engine_status() {
    let (engine, emu) = not_found();
    assert_eq!(
        about_lines(&engine, &emu),
        [
            "LoHuWiKa Studio 0.0.0",
            "LoHuWiKa engine: not connected",
            "lohuwika-emu: not connected"
        ]
    );
}

#[test]
fn not_connected_contains_no_engine_or_api_version() {
    let (engine, emu) = not_found();
    let lines = about_lines(&engine, &emu);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[1], "LoHuWiKa engine: not connected");
    assert!(!lines[1].contains(|c: char| c.is_ascii_digit()));
    assert!(!lines[2].contains(|c: char| c.is_ascii_digit()));
    assert!(lines.iter().all(|line| !line.contains("API")));
}

#[test]
fn shows_real_versions() {
    let compat = Compat {
        engine_api: Version { major: 1, minor: 0 },
        ..Compat::CURRENT
    };
    let engine = compat.engine_status(Probe::Found(EngineInfo {
        version: "0.3".to_string(),
        api: Version { major: 1, minor: 0 },
    }));
    let emu = compat.emu_status(Probe::Found(EmuInfo {
        version: "0.0.0".to_string(),
        protocol: ProtocolRange { min: 0, max: 0 },
    }));
    assert_eq!(
        about_lines(&engine, &emu),
        [
            "LoHuWiKa Studio 0.0.0",
            "LoHuWiKa engine: 0.3 (API 1.0)",
            "lohuwika-emu: 0.0.0 (protocol 0)"
        ]
    );
}

#[test]
fn shows_real_versions_also_when_incompatible() {
    let engine = Compat::CURRENT.engine_status(Probe::Found(EngineInfo {
        version: "2.0.0".to_string(),
        api: Version { major: 2, minor: 0 },
    }));
    let (_, emu) = not_found();
    assert_eq!(
        about_lines(&engine, &emu)[1],
        "LoHuWiKa engine: 2.0.0 (API 2.0)"
    );
}

#[test]
fn not_connected_when_not_found_both() {
    let (engine, emu) = not_found();
    let lines = about_lines(&engine, &emu);
    assert_eq!(lines[1], "LoHuWiKa engine: not connected");
    assert_eq!(lines[2], "lohuwika-emu: not connected");
}

#[test]
fn not_connected_but_unknown_says_version_unknown() {
    let engine = Compat::CURRENT.engine_status(Probe::Unknown(studio_core::Unknown {
        ended: studio_core::Ended::TimedOut,
        reason: None,
        first_line: String::new(),
    }));
    let (_, emu) = not_found();
    assert_eq!(
        about_lines(&engine, &emu)[1],
        "LoHuWiKa engine: version unknown"
    );
}
