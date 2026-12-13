// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! Test helper only (studio#004): stands in for `mspice run -o <result> <case>`
//! to test process handling. The first line of the case file says what to do:
//!
//! - `ok`: write a small CSV, exit 0.
//! - `sleep <ms>`: write a partial CSV, wait, finish it, exit 0.
//! - `hang`: write a partial CSV, then wait forever.
//! - `fail <code> <text>`: write a partial CSV and `<text>` to stderr, exit `<code>`.
//! - `tick <file>`: append a line to `<file>` every 20 ms, forever.
//!
//! Equality and result content are checked with the real `mspice`.

use std::fs;
use std::io::Write as _;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (Some(result), Some(case)) = (args.get(3), args.get(4)) else {
        let _ = writeln!(
            std::io::stderr(),
            "usage: fake-engine run -o <result> <case>"
        );
        return ExitCode::from(2);
    };
    let command = fs::read_to_string(case).unwrap_or_default();
    let words: Vec<&str> = command
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect();
    let partial = "time,v(a)\n0,0\n";
    match words.as_slice() {
        ["ok"] => write(result, "time,v(a)\n0,0\n1e-06,1\n"),
        ["sleep", ms] => {
            let _ = write(result, partial);
            sleep(Duration::from_millis(ms.parse().unwrap_or(0)));
            write(result, "time,v(a)\n0,0\n1e-06,1\n")
        }
        ["hang"] => {
            let _ = write(result, partial);
            loop {
                sleep(Duration::from_millis(100));
            }
        }
        ["fail", code, text @ ..] => {
            let _ = write(result, partial);
            let _ = writeln!(std::io::stderr(), "{}", text.join(" "));
            let _ = writeln!(std::io::stderr(), "second line");
            ExitCode::from(code.parse::<u8>().unwrap_or(1))
        }
        ["tick", file] => loop {
            if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(file) {
                let _ = writeln!(f, "tick");
            }
            sleep(Duration::from_millis(20));
        },
        _ => {
            let _ = writeln!(std::io::stderr(), "fake-engine: unknown case command");
            ExitCode::from(3)
        }
    }
}

fn write(path: &str, text: &str) -> ExitCode {
    match fs::write(path, text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(4),
    }
}
