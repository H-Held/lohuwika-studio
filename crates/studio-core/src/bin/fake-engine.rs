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
//! Also (studio#019): `test <project file> [--test <name>] [--json] [-o <result>]
//! [--threads <n>]` stands in for `lohuwika test`. Each `[[tests]]` entry has
//! `fake = "..."`: `pass`, `fail <time> <value>`, `crash <code> <text>`,
//! `hang`, `sleep <ms>` (then pass), `tick <file>` (append a line every
//! 20 ms, forever), `quiet` (exit 0, no JSON). Without `--test`: all tests, crashes as
//! `error` entries. Top-level `fake_args_log = "<file>"`: every call appends
//! its arguments, tab separated, as one line.
//!
//! Equality and result content are checked with the real `lohuwika`.

use std::fmt::Write as _;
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
        Some("test") => return test(&args),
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

/// Result CSV of a fake test: 11 samples, 0 to 1 ms.
fn test_result() -> String {
    let mut text = String::from("time,v(in),v(out),i(r1)\n");
    for n in 0..=10_u32 {
        let t = f64::from(n) * 1e-4;
        let _ = writeln!(
            text,
            "{t:e},5,{},{}",
            f64::from(n) * 0.5,
            f64::from(n) * 1e-3
        );
    }
    text
}

/// JSON object of one finished test and its exit code.
fn test_entry(name: &str, fake: &str) -> (String, u8) {
    let words: Vec<&str> = fake.split_whitespace().collect();
    let name = serde_json::Value::from(name);
    match words.as_slice() {
        ["fail", time, value] => (
            format!(
                "{{\"name\":{name},\"status\":\"fail\",\"duration_ms\":12,\"failure\":{{\"check\":\"v(out) max\",\"probe\":\"v(out)\",\"value\":{value},\"unit\":\"V\",\"time\":{time}}}}}"
            ),
            3,
        ),
        ["crash", _, text @ ..] => (
            format!(
                "{{\"name\":{name},\"status\":\"error\",\"duration_ms\":1,\"failure\":null,\"message\":{}}}",
                serde_json::Value::from(text.join(" "))
            ),
            1,
        ),
        _ => (
            format!("{{\"name\":{name},\"status\":\"pass\",\"duration_ms\":7,\"failure\":null}}"),
            0,
        ),
    }
}

fn test(args: &[String]) -> ExitCode {
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    let Some(file) = args.get(2) else {
        let _ = writeln!(std::io::stderr(), "usage: fake-engine test <project file>");
        return ExitCode::from(2);
    };
    let table: toml::Table = fs::read_to_string(file)
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    if let Some(log) = table.get("fake_args_log").and_then(toml::Value::as_str)
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.get(1..).unwrap_or_default().join("\t"));
    }
    let tests: Vec<(String, String)> = table
        .get("tests")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .map(|t| {
            let text = |key: &str| {
                t.get(key)
                    .and_then(toml::Value::as_str)
                    .unwrap_or("")
                    .to_string()
            };
            (text("name"), text("fake"))
        })
        .collect();
    let chosen: Vec<&(String, String)> = match value("--test") {
        Some(name) => {
            let found: Vec<_> = tests.iter().filter(|(n, _)| n == name).collect();
            if found.is_empty() {
                let _ = writeln!(std::io::stderr(), "error: no test '{name}'");
                return ExitCode::from(2);
            }
            found
        }
        None => tests.iter().collect(),
    };
    let single = value("--test").is_some();
    if let Some(result) = value("-o") {
        let _ = fs::write(result, test_result());
    }
    let mut entries = Vec::new();
    let mut code = 0;
    for (name, fake) in chosen {
        let words: Vec<&str> = fake.split_whitespace().collect();
        match words.as_slice() {
            ["hang"] => loop {
                sleep(Duration::from_millis(100));
            },
            ["tick", file] => loop {
                if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(file) {
                    let _ = writeln!(f, "tick");
                }
                sleep(Duration::from_millis(20));
            },
            ["quiet"] if single => return ExitCode::SUCCESS,
            ["sleep", ms] => sleep(Duration::from_millis(ms.parse().unwrap_or(0))),
            ["crash", exit, text @ ..] if single => {
                let _ = writeln!(std::io::stderr(), "fake-engine: test {name}");
                let _ = writeln!(std::io::stderr(), "{}", text.join(" "));
                return ExitCode::from(exit.parse::<u8>().unwrap_or(1));
            }
            _ => {}
        }
        let (entry, exit) = test_entry(name, fake);
        entries.push(entry);
        code = code.max(exit);
    }
    if args.iter().any(|a| a == "--json") {
        println!(
            "{{\"test_report_version\":\"1.0\",\"lohuwika\":\"fake\",\"tests\":[{}]}}",
            entries.join(",")
        );
    }
    ExitCode::from(code)
}
