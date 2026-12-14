// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use studio_core::Version;

#[test]
fn accepts_supported_major() {
    for (text, major, minor) in [
        ("1.0", 1, 0),
        ("1.27", 1, 27),
        ("0.3", 0, 3),
        ("4294967295.4294967295", u32::MAX, u32::MAX),
    ] {
        let version = Version::parse(text).unwrap();
        assert_eq!(version, Version { major, minor });
        assert_eq!(version.to_string(), text);
        assert_eq!(version.require_major(major), Ok(version));
    }
}

#[test]
fn rejects_unknown_major() {
    for (text, supported) in [("2.0", 1), ("0.9", 1), ("1.0", 0)] {
        let error = Version::parse(text)
            .unwrap()
            .require_major(supported)
            .unwrap_err();
        assert_eq!(error.code(), "STU002");
        assert_eq!(
            error.to_string(),
            format!("version {text} is not supported, supported versions are {supported}.x")
        );
    }
}

#[test]
fn rejects_invalid_text() {
    for text in [
        "",
        "1",
        "1.",
        ".1",
        "1.2.3",
        "v1.2",
        "+1.2",
        "-1.2",
        "1.x",
        " 1.2",
        "1.2\n",
        "01.2",
        "1.02",
        "4294967296.0",
    ] {
        let error = Version::parse(text).expect_err(text);
        assert_eq!(error.code(), "STU001", "{text}");
        assert_eq!(
            error.to_string(),
            format!("invalid version '{text}', expected MAJOR.MINOR")
        );
    }
}
