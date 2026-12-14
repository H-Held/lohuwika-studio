// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Test helper only (studio#004): stands in for
//! `lohuwika run -o <result> [--report json <report>] <case>` to test process
//! handling. The first line of the case file says what to do:
//!
//! - `ok`: write a small CSV, exit 0. No report.
//! - `report <code> <file>` (studio#014): write a small CSV, copy `<file>` to
//!   the report, exit `<code>`.
//! - `sleep <ms>`: write a partial CSV, wait, finish it, exit 0.
//! - `hang`: write a partial CSV, then wait forever.
//! - `fail <code> <text>`: write a partial CSV, an empty report (`{}`) and
//!   `<text>` to stderr, exit `<code>`.
//! - `tick <file>`: append a line to `<file>` every 20 ms, forever.
//!
//! Also (studio#015): `--help` prints a usage text; it lists `lohuwika check`
//! only if the environment variable `FAKE_ENGINE_CHECK` is set.
//! `check <case>`: with `fail <code> <text>` as above (no CSV), else exit 0.
//!
//! Equality and result content are checked with the real `lohuwika`.

use std::fs;
use std::io::Write as _;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--help") => return help(),
        Some("check") => return check(args.get(2)),
        _ => {}
    }
    let value = |flag: &str, skip: usize| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1 + skip))
    };
    let report = value("--report", 1);
    let (Some(result), Some(case)) = (value("-o", 0), args.last().filter(|_| args.len() > 3))
    else {
        let _ = writeln!(
            std::io::stderr(),
            "usage: fake-engine run -o <result> [--report json <report>] <case>"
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
        ["report", code, file] => {
            let _ = write(result, "time,v(a)\n0,0\n1e-06,1\n");
            if let Some(report) = report {
                let _ = fs::copy(file, report);
            }
            ExitCode::from(code.parse::<u8>().unwrap_or(1))
        }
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
            if let Some(report) = report {
                let _ = write(report, "{}");
            }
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

fn help() -> ExitCode {
    println!("Usage:\n  lohuwika run [options] <netlist>   simulate a SPICE netlist");
    if std::env::var_os("FAKE_ENGINE_CHECK").is_some() {
        println!("  lohuwika check <netlist>           check a netlist without simulation");
    }
    ExitCode::SUCCESS
}

fn check(case: Option<&String>) -> ExitCode {
    let command = case
        .and_then(|case| fs::read_to_string(case).ok())
        .unwrap_or_default();
    let words: Vec<&str> = command
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect();
    if let ["fail", code, text @ ..] = words.as_slice() {
        let _ = writeln!(std::io::stderr(), "{}", text.join(" "));
        return ExitCode::from(code.parse::<u8>().unwrap_or(1));
    }
    ExitCode::SUCCESS
}

fn write(path: &str, text: &str) -> ExitCode {
    match fs::write(path, text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(4),
    }
}
