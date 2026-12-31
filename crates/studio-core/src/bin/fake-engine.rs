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
//! Also (studio#005): `progress <code> <ms> <file>`: with `--progress=json`,
//! write each line of `<file>` to stderr, `<ms>` apart; then a small CSV,
//! exit `<code>`. Without the option no lines, as the real engine.
//!
//! Also (studio#006): a later line `args <file>` appends all arguments after
//! the program name, tab separated, as one line to `<file>`.
//!
//! Also (studio#015): `--help` prints a usage text; it lists `lohuwika check`
//! only if the environment variable `FAKE_ENGINE_CHECK` is set.
//! `check <case>`: with `fail <code> <text>` as above (no CSV), else exit 0.
//!
//! Also (studio#019): `test <project file> [--test <name>]... [--json] [-o <csv>]`
//! stands in for `lohuwika test` (LoHuWiKa `docs/api/test.md`): test report
//! 1.0 on stdout with `--json`, else text lines; exit 0 all pass, 3 a `fail`
//! and no `error`, 1 a test in `error`, 2 command line errors (unknown option
//! such as `--threads`, E1441 unknown test, E1443 `-o` without exactly one
//! `--test`) with the line `Run 'lohuwika --help' for usage.` last on stderr.
//! `-o` is written for `pass` and `fail` only. Each `[[tests]]` entry has
//! `fake = "..."`: `pass`, `fail <time> <value>`, `error <message>` (status
//! `error`), `crash <code> <text>` (process ends with `code`, no JSON),
//! `hang`, `sleep <ms>` (then pass), `tick <file>` (append a line every
//! 20 ms, forever), `quiet` (exit 0, no output). Top-level
//! `fake_args_log = "<file>"`: every call appends its arguments, tab
//! separated, as one line.
//!
//! `test` also takes `--library <dir>` (repeatable, studio#046); with the
//! top-level key `fake_needs_library = true` and no `--library` it writes
//! `<file>:1: error E1516: devices: ...` to stderr and exits 1, as
//! `lohuwika test` for a project with devices (LoHuWiKa#335).
//!
//! Also (studio#021): `--version` alone prints `LoHuWiKa 0.0.9-fake`.
//! `report <project file> (--list-checks | --pdf <file> [--watch])` stands
//! in for `lohuwika report` (LoHuWiKa `docs/api/report.md`). Keys of the
//! project file: `fake_old = true`: usage error `unknown command 'report'`,
//! exit 2 (LoHuWiKa without #096). `fake_fail = "<text>"`: `<text>` on
//! stderr, exit 1. `fake_list = "<lines>"`: output of `--list-checks`;
//! missing: `error E1302: ...`, exit 1. `--pdf`: writes a small PDF, prints
//! `report: wrote <file> (<n> checks, 0 FAIL)`. `--watch`: then every
//! 50 ms, on a change of the project file, writes again and prints
//! `report: regenerated <file> (<n> checks, 0 FAIL)`; `fake_tick =
//! "<file>"`: appends a line every 20 ms while watching. A folder as project
//! has no keys. `fake_args_log` as for `test`.
//!
//! Also (studio#007): `--version --json` prints the default line of
//! LoHuWiKa#020 (API 0.1), or runs the script `fake-version.txt` next to the
//! program; see `src/fake_version.rs`.
//!
//! Also (studio#009): `run ... --cosim <toml> --events <file> <case>`
//! stands in for a co-simulation (LoHuWiKa `docs/api/cosim.md`): reads
//! `address` (`tcp:<host>:<port>`), `name` and `timeout_ms` of the first
//! `[[endpoint]]`, connects (else E1020, no CSV), sends `advance 1` to
//! `advance 10` as text lines, 20 ms apart, writes one CSV row and one
//! event line per answer `ok <k>`, then `bye`. No answer within
//! `timeout_ms`: E1022; connection closed: E1023; both with the CSV up to
//! the stop and `# stopped at <t> s`, exit 1. Top-level `fake_args_log =
//! "<file>"` in the cosim file: the arguments are appended, tab separated.
//!
//! Also (studio#022): `live <code> <ms> <file>`: with `--live stdout`, write
//! each line of `<file>` to stdout, `<ms>` apart, then exit `<code>`; a code
//! other than 0 and 3 also writes `lohuwika: error: fake live failed` to
//! stderr. Without `--live` (the rerun of one run, `--mc <k> -o <dir>/`):
//! write `<dir>/1.csv` to `<dir>/<k>.csv`, exit 0.
//!
//! Also (studio#020): `check-project <project file> [--library <dir>]... --json`
//! stands in for `lohuwika check-project` (LoHuWiKa `docs/api/project.md`).
//! Keys of the project file: `fake_check = "<json>"`: printed on stdout,
//! exit 1 (0 when it has no `"code"`); missing: a clean answer, exit 0.
//! `fake_old = true`: usage error `unknown command 'check-project'`, exit 2.
//! `fake_args_log` as for `test`.
//!
//! Also (studio#012): `session` stands in for `lohuwika session` (LoHuWiKa
//! `docs/api/session.md`), one signal `v(a)` that is the time. The first line
//! of the netlist: `session ok`, `session exit <code>` (ends at the first
//! `advance` with a line on stderr) or `session hang` (never answers an
//! `advance`, also not after the input closed).
//!
//! Equality and result content are checked with the real `lohuwika`.

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpStream;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

#[path = "../fake_version.rs"]
mod fake_version;

fn session() -> ExitCode {
    let mut words: Vec<String> = Vec::new();
    let mut time = 0.0;
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let ask: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();
        let param = |key: &str| ask["params"][key].clone();
        let result = match ask["method"].as_str() {
            Some("load") => {
                let file = param("netlist").as_str().unwrap_or_default().to_string();
                let text = fs::read_to_string(file).unwrap_or_default();
                let first = text.lines().next().unwrap_or_default();
                words = first.split_whitespace().map(str::to_string).collect();
                serde_json::json!({"time": 0.0, "signals": ["v(a)"], "warnings": []})
            }
            Some("advance") => {
                match words.get(1).map(String::as_str) {
                    Some("exit") => {
                        let _ = writeln!(std::io::stderr(), "fake session failed");
                        let code = words.get(2).and_then(|w| w.parse().ok());
                        return ExitCode::from(code.unwrap_or(1));
                    }
                    Some("hang") => loop {
                        sleep(Duration::from_secs(1));
                    },
                    _ => {}
                }
                time = param("until").as_f64().unwrap_or(time);
                serde_json::json!({"time": time, "done": true, "notices": []})
            }
            Some("get") => serde_json::json!({"time": [time], "signals": {"v(a)": [time]}}),
            _ => serde_json::json!({}),
        };
        println!(
            "{}",
            serde_json::json!({"jsonrpc": "2.0", "id": ask["id"], "lohuwika_api": "0.1", "result": result})
        );
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--help") => return help(),
        Some("check") => return check(args.get(2)),
        Some("test") => return test(&args),
        Some("report") => return report(&args),
        Some("check-project") => return check_project(&args),
        Some("session") => return session(),
        Some("--version") if args.len() == 2 => {
            println!("LoHuWiKa 0.0.9-fake");
            return ExitCode::SUCCESS;
        }
        Some("--version") => {
            return fake_version::main(
                r#"{"api":"0.1","library_format":"0.2","name":"lohuwika","protocol":0,"version":"0.1.0"}"#,
            );
        }
        _ => {}
    }
    let value = |flag: &str, skip: usize| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1 + skip))
    };
    let report = value("--report", 1);
    let live = args.iter().any(|a| a == "--live");
    let (result, Some(case)) = (value("-o", 0), args.last().filter(|_| args.len() > 3)) else {
        let _ = writeln!(
            std::io::stderr(),
            "usage: fake-engine run -o <result> [--report json <report>] <case>"
        );
        return ExitCode::from(2);
    };
    if let (Some(cosim), Some(result)) = (value("--cosim", 0), result) {
        return cosim_run(&args, cosim, value("--events", 0), result);
    }
    let command = fs::read_to_string(case).unwrap_or_default();
    let words: Vec<&str> = command
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect();
    for log in command
        .lines()
        .filter_map(|line| line.strip_prefix("args "))
    {
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log.trim())
        {
            let _ = writeln!(f, "{}", args.get(1..).unwrap_or_default().join("\t"));
        }
    }
    if let ["live", code, ms, file] = words.as_slice() {
        return live_case(live, value("--mc", 0), result, code, ms, file);
    }
    let Some(result) = result else {
        let _ = writeln!(std::io::stderr(), "fake-engine: -o missing");
        return ExitCode::from(2);
    };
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
        ["progress", code, ms, file] => {
            if args.iter().any(|a| a == "--progress=json") {
                let delay = Duration::from_millis(ms.parse().unwrap_or(0));
                for line in fs::read_to_string(file).unwrap_or_default().lines() {
                    let mut stderr = std::io::stderr();
                    let _ = writeln!(stderr, "{line}");
                    let _ = stderr.flush();
                    sleep(delay);
                }
            }
            let _ = write(result, "time,v(a)\n0,0\n1e-06,1\n");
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

/// `live <code> <ms> <file>` (studio#022).
fn live_case(
    live: bool,
    runs: Option<&String>,
    result: Option<&String>,
    code: &str,
    ms: &str,
    file: &str,
) -> ExitCode {
    let code = code.parse::<u8>().unwrap_or(1);
    if !live {
        let (Some(runs), Some(dir)) = (runs.and_then(|r| r.parse::<u32>().ok()), result) else {
            return ExitCode::from(2);
        };
        let _ = fs::create_dir_all(dir);
        for run in 1..=runs {
            let _ = write(
                &format!("{dir}{run}.csv"),
                &format!("time,v(a)\n0,0\n1e-06,{run}\n"),
            );
        }
        return ExitCode::SUCCESS;
    }
    let delay = Duration::from_millis(ms.parse().unwrap_or(0));
    let mut stdout = std::io::stdout();
    for line in fs::read_to_string(file).unwrap_or_default().lines() {
        if writeln!(stdout, "{line}")
            .and_then(|()| stdout.flush())
            .is_err()
        {
            return ExitCode::from(1);
        }
        sleep(delay);
    }
    if code != 0 && code != 3 {
        let _ = writeln!(std::io::stderr(), "lohuwika: error: fake live failed");
    }
    ExitCode::from(code)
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

/// Status of a finished fake test: `pass`, `fail` or `error`.
fn test_status(fake: &str) -> &'static str {
    match fake.split_whitespace().next() {
        Some("fail") => "fail",
        Some("error") => "error",
        _ => "pass",
    }
}

/// JSON object and text line of one finished test.
fn test_entry(name: &str, fake: &str) -> (String, String) {
    let words: Vec<&str> = fake.split_whitespace().collect();
    let json_name = serde_json::Value::from(name);
    match words.as_slice() {
        ["fail", time, value] => (
            format!(
                "{{\"name\":{json_name},\"status\":\"fail\",\"duration_ms\":12,\"failure\":{{\"check\":\"v(out) max\",\"probe\":\"v(out)\",\"value\":{value},\"unit\":\"V\",\"time\":{time}}}}}"
            ),
            format!("FAIL {name}: v(out) max = {value} V at {time} s (12 ms)"),
        ),
        ["error", text @ ..] => {
            let message = text.join(" ");
            (
                format!(
                    "{{\"name\":{json_name},\"status\":\"error\",\"duration_ms\":1,\"failure\":null,\"message\":{}}}",
                    serde_json::Value::from(message.as_str())
                ),
                format!("ERROR {name}: {message}"),
            )
        }
        _ => (
            format!(
                "{{\"name\":{json_name},\"status\":\"pass\",\"duration_ms\":7,\"failure\":null}}"
            ),
            format!("PASS {name} (7 ms)"),
        ),
    }
}

/// Command line error of `lohuwika test`: exit 2.
fn usage_error(text: &str) -> ExitCode {
    let _ = writeln!(
        std::io::stderr(),
        "lohuwika: error {text}\nRun 'lohuwika --help' for usage."
    );
    ExitCode::from(2)
}

fn test(args: &[String]) -> ExitCode {
    let Some(file) = args.get(2) else {
        return usage_error("missing project file");
    };
    let mut names: Vec<&String> = Vec::new();
    let mut output: Option<&String> = None;
    let mut json = false;
    let mut libraries: Vec<&String> = Vec::new();
    let mut rest = args.iter().skip(3);
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--test" => match rest.next() {
                Some(name) => names.push(name),
                None => return usage_error("--test needs a name"),
            },
            "-o" | "--output" => match rest.next() {
                Some(path) => output = Some(path),
                None => return usage_error("-o needs a file"),
            },
            "--json" => json = true,
            "--library" => match rest.next() {
                Some(dir) => libraries.push(dir),
                None => return usage_error("option --library needs a directory"),
            },
            other => return usage_error(&format!("unknown option '{other}'")),
        }
    }
    let table: toml::Table = fs::read_to_string(file)
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    if let Some(log) = table.get("fake_args_log").and_then(toml::Value::as_str)
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.get(1..).unwrap_or_default().join("\t"));
    }
    if table
        .get("fake_needs_library")
        .and_then(toml::Value::as_bool)
        == Some(true)
        && libraries.is_empty()
    {
        let _ = writeln!(
            std::io::stderr(),
            "{file}:1: error E1516: devices: devices need a part library: give --library <dir>"
        );
        return ExitCode::from(1);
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
    if let Some(name) = names.iter().find(|n| !tests.iter().any(|(t, _)| t == **n)) {
        return usage_error(&format!("E1441 unknown test '{name}'"));
    }
    if output.is_some() && names.len() != 1 {
        return usage_error("E1443 -o needs exactly one --test");
    }
    let chosen: Vec<&(String, String)> = tests
        .iter()
        .filter(|(n, _)| names.is_empty() || names.contains(&n))
        .collect();
    let mut entries = Vec::new();
    let mut lines = Vec::new();
    let (mut passed, mut failed, mut errors) = (0, 0, 0);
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
            ["quiet"] => return ExitCode::SUCCESS,
            ["sleep", ms] => sleep(Duration::from_millis(ms.parse().unwrap_or(0))),
            ["crash", exit, text @ ..] => {
                let _ = writeln!(std::io::stderr(), "fake-engine: test {name}");
                let _ = writeln!(std::io::stderr(), "{}", text.join(" "));
                return ExitCode::from(exit.parse::<u8>().unwrap_or(1));
            }
            _ => {}
        }
        let status = test_status(fake);
        match status {
            "fail" => failed += 1,
            "error" => errors += 1,
            _ => passed += 1,
        }
        if status != "error"
            && let Some(result) = output
        {
            let _ = fs::write(result, test_result());
        }
        let (entry, line) = test_entry(name, fake);
        entries.push(entry);
        lines.push(line);
    }
    if json {
        println!(
            "{{\"test_report_version\":\"1.0\",\"tests\":[{}]}}",
            entries.join(",")
        );
    } else {
        for line in lines {
            println!("{line}");
        }
        println!("{passed} passed, {failed} failed, {errors} errors");
    }
    if errors > 0 {
        ExitCode::from(1)
    } else if failed > 0 {
        ExitCode::from(3)
    } else {
        ExitCode::SUCCESS
    }
}

/// Length and modification time of `path`.
fn stamp(path: &str) -> Option<(u64, std::time::SystemTime)> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
}

fn check_project(args: &[String]) -> ExitCode {
    let Some(project) = args.get(2) else {
        return usage_error("check-project needs a project file or folder");
    };
    let table: toml::Table = fs::read_to_string(project)
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    let text = |key: &str| table.get(key).and_then(toml::Value::as_str);
    if let Some(log) = text("fake_args_log")
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.get(1..).unwrap_or_default().join("\t"));
    }
    if table.get("fake_old").and_then(toml::Value::as_bool) == Some(true) {
        return usage_error_plain("unknown command 'check-project'");
    }
    match text("fake_check") {
        Some(answer) => {
            println!("{answer}");
            ExitCode::from(u8::from(answer.contains("\"code\"")))
        }
        None => {
            let answer = serde_json::json!({
                "project_check_version": "1.0",
                "project_format": "1.0",
                "project": project,
                "errors": [],
            });
            println!("{answer}");
            ExitCode::SUCCESS
        }
    }
}

fn report(args: &[String]) -> ExitCode {
    let Some(project) = args.get(2) else {
        return usage_error("report needs a project, netlist or folder");
    };
    let table: toml::Table = fs::read_to_string(project)
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    let text = |key: &str| table.get(key).and_then(toml::Value::as_str);
    if let Some(log) = text("fake_args_log")
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.get(1..).unwrap_or_default().join("\t"));
    }
    if table.get("fake_old").and_then(toml::Value::as_bool) == Some(true) {
        return usage_error_plain("unknown command 'report'");
    }
    if let Some(fail) = text("fake_fail") {
        let _ = writeln!(std::io::stderr(), "{fail}");
        return ExitCode::from(1);
    }
    let Some(list) = text("fake_list") else {
        let _ = writeln!(
            std::io::stderr(),
            "error E1302: no check results found; run the project first"
        );
        return ExitCode::from(1);
    };
    if args.iter().any(|a| a == "--list-checks") {
        print!("{list}");
        return ExitCode::SUCCESS;
    }
    let Some(pdf) = args
        .iter()
        .position(|a| a == "--pdf")
        .and_then(|i| args.get(i + 1))
    else {
        return usage_error_plain("report needs --pdf <file> or --list-checks");
    };
    let count = list.lines().filter(|l| !l.trim().is_empty()).count();
    if fs::write(pdf, "%PDF-1.7\n% fake report\n%%EOF\n").is_err() {
        let _ = writeln!(
            std::io::stderr(),
            "error E1301: cannot write report '{pdf}'"
        );
        return ExitCode::from(1);
    }
    println!("report: wrote {pdf} ({count} checks, 0 FAIL)");
    if !args.iter().any(|a| a == "--watch") {
        return ExitCode::SUCCESS;
    }
    let tick = text("fake_tick").map(str::to_string);
    let mut last = stamp(project);
    let mut n = 0_u32;
    loop {
        sleep(Duration::from_millis(20));
        if let Some(file) = &tick
            && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(file)
        {
            let _ = writeln!(f, "tick");
        }
        n += 1;
        if !n.is_multiple_of(3) {
            continue;
        }
        let now = stamp(project);
        if now != last {
            last = now;
            let _ = fs::write(pdf, "%PDF-1.7\n% fake report again\n%%EOF\n");
            println!("report: regenerated {pdf} ({count} checks, 0 FAIL)");
        }
    }
}

/// Usage error as `lohuwika` prints it: `lohuwika: error: <text>`, exit 2.
fn usage_error_plain(text: &str) -> ExitCode {
    let _ = writeln!(
        std::io::stderr(),
        "lohuwika: error: {text}\nRun 'lohuwika --help' for usage."
    );
    ExitCode::from(2)
}

/// Fake co-simulation run (studio#009).
fn cosim_run(args: &[String], cosim: &str, events: Option<&String>, result: &str) -> ExitCode {
    let table: toml::Table = fs::read_to_string(cosim)
        .unwrap_or_default()
        .parse()
        .unwrap_or_default();
    if let Some(log) = table.get("fake_args_log").and_then(toml::Value::as_str)
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.get(1..).unwrap_or_default().join("\t"));
    }
    let endpoint = table
        .get("endpoint")
        .and_then(toml::Value::as_array)
        .and_then(|list| list.first())
        .cloned()
        .unwrap_or_else(|| toml::Value::Table(toml::Table::new()));
    let text = |key: &str| {
        endpoint
            .get(key)
            .and_then(toml::Value::as_str)
            .unwrap_or("")
    };
    let name = text("name").to_string();
    let address = text("address").to_string();
    let timeout = endpoint
        .get("timeout_ms")
        .and_then(toml::Value::as_integer)
        .and_then(|ms| u64::try_from(ms).ok())
        .unwrap_or(10_000);
    let error = |line: String| {
        let _ = writeln!(std::io::stderr(), "lohuwika: error {line}");
        ExitCode::from(1)
    };
    let connected = address
        .strip_prefix("tcp:")
        .ok_or_else(|| "not a tcp address".to_string())
        .and_then(|host| TcpStream::connect(host).map_err(|e| e.to_string()));
    let stream = match connected {
        Ok(stream) => stream,
        Err(reason) => {
            return error(format!(
                "E1020: endpoint {name}: cannot connect to {address}: {reason}"
            ));
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(timeout)));
    let Ok(mut writer) = stream.try_clone() else {
        return ExitCode::from(1);
    };
    let mut reader = BufReader::new(stream);
    let mut csv = String::from("time,v(a)\n");
    let mut lines = String::new();
    for k in 1..=10_u32 {
        sleep(Duration::from_millis(20));
        let t = f64::from(k) * 1e-4;
        let sent = writeln!(writer, "advance {k}").is_ok();
        let mut answer = String::new();
        let read = reader.read_line(&mut answer);
        let stop = match read {
            Ok(n) if n > 0 && sent && answer.trim() == format!("ok {k}") => None,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                let _ = writeln!(writer, "bye P0006");
                Some(format!(
                    "E1022: endpoint {name}: no reply within {timeout} ms"
                ))
            }
            _ => Some(format!("E1023: endpoint {name} stopped: done")),
        };
        if let Some(line) = stop {
            let _ = writeln!(csv, "# stopped at {:e} s", f64::from(k - 1) * 1e-4);
            let _ = fs::write(result, &csv);
            if let Some(events) = events {
                let _ = fs::write(events, &lines);
            }
            return error(line);
        }
        let _ = writeln!(csv, "{t:e},{}", k % 2);
        let _ = writeln!(
            lines,
            "{{\"endpoint\":\"{name}\",\"kind\":\"edge\",\"pin\":\"LED\",\"t\":{t},\"value\":{}}}",
            k % 2
        );
    }
    let _ = writeln!(writer, "bye");
    if let Some(events) = events {
        let _ = fs::write(events, &lines);
    }
    write(result, &csv)
}
