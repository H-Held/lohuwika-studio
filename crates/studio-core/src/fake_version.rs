// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Test helper only (studio#007), shared by `fake-engine` and `fake-emu`:
//! answers `--version --json`. Not part of the library.
//!
//! Without a file `fake-version.txt` next to the program: prints `default`,
//! exit 0. With the file: lines up to a line `---` are commands, the rest is
//! printed to stdout as it is. Commands:
//!
//! - `sleep <ms>`: wait first.
//! - `tick <file>`: append a line to `<file>` every 20 ms, forever.
//! - `stderr <text>`: print `<text>` to stderr.
//! - `exit <code>`: exit code at the end (default 0).

use std::fs;
use std::io::Write as _;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

pub fn main(default: &str) -> ExitCode {
    let script = std::env::current_exe()
        .ok()
        .and_then(|exe| fs::read_to_string(exe.with_file_name("fake-version.txt")).ok());
    let Some(script) = script else {
        println!("{default}");
        return ExitCode::SUCCESS;
    };
    let (commands, output) = script.split_once("---\n").unwrap_or((script.as_str(), ""));
    let mut code = 0_u8;
    for line in commands.lines() {
        let (command, value) = line.split_once(' ').unwrap_or((line, ""));
        match command {
            "sleep" => sleep(Duration::from_millis(value.parse().unwrap_or(0))),
            "tick" => loop {
                if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(value) {
                    let _ = writeln!(file, "tick");
                }
                sleep(Duration::from_millis(20));
            },
            "stderr" => {
                let _ = writeln!(std::io::stderr(), "{value}");
            }
            "exit" => code = value.parse().unwrap_or(1),
            _ => {}
        }
    }
    let mut out = std::io::stdout();
    let _ = out.write_all(output.as_bytes());
    let _ = out.flush();
    ExitCode::from(code)
}
