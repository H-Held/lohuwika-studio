// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use studio_core::about_lines;

#[test]
fn shows_studio_version_and_engine_status() {
    assert_eq!(
        about_lines(),
        ["LoHuWiKa Studio 0.0.0", "LoHuWiKa engine: not connected"]
    );
}

#[test]
fn contains_no_engine_or_api_version() {
    let lines = about_lines();
    assert_eq!(lines.len(), 2);
    assert!(!lines[1].contains(|c: char| c.is_ascii_digit()));
    assert!(lines.iter().all(|line| !line.contains("API")));
}
