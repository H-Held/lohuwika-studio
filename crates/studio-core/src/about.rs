// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

/// Text lines of the about dialog.
pub fn about_lines() -> Vec<String> {
    vec![
        format!("LoHuWiKa Studio {}", env!("CARGO_PKG_VERSION")),
        "LoHuWiKa engine: not connected".to_string(),
    ]
}
