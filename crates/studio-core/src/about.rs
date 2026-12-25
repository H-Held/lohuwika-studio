// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use crate::Status;

/// Text lines of the about dialog: Studio version, then the engine and emu
/// lines of the last check (studio#007 R7).
pub fn about_lines(engine: &Status, emu: &Status) -> Vec<String> {
    vec![
        format!("LoHuWiKa Studio {}", env!("CARGO_PKG_VERSION")),
        engine.about_line(),
        emu.about_line(),
    ]
}
