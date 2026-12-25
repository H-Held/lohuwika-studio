// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Test helper only (studio#007): stands in for `lohuwika-emu --version
//! --json` (emu#003). Default line: protocol 0 to 0. Script: see
//! `src/fake_version.rs`.

use std::io::Write as _;
use std::process::ExitCode;

#[path = "../fake_version.rs"]
mod fake_version;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version", "--json"] {
        return fake_version::main(
            r#"{"name":"lohuwika-emu","version":"0.0.0","protocol":{"min":0,"max":0}}"#,
        );
    }
    let _ = writeln!(std::io::stderr(), "usage: fake-emu --version --json");
    ExitCode::from(2)
}
