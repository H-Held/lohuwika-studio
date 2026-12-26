// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Test helper only (studio#007, studio#009): stands in for `lohuwika-emu`.
//!
//! - `--version --json` (emu#003): default line protocol 0 to 0. Script: see
//!   `src/fake_version.rs`.
//! - `list-targets`: table as lohuwika-emu prints it, targets `scripted`,
//!   `esp32s3`, `atmega328p`.
//! - `serve --target <id> --firmware <file> --listen tcp:<host>:<port>`:
//!   binds, prints `listening on tcp:<host>:<port>`, serves one fake
//!   engine (`fake-engine run --cosim`): answers each line `advance <k>`
//!   with `ok <k>`, ends at `bye`. Ends with exit 0 when the connection
//!   closes.
//!
//! A file `fake-emu.txt` next to the program changes this, one command per
//! line:
//!
//! - `targets <id>...`: list these targets instead.
//! - `targets-fail <text>`: `list-targets` prints `<text>` to stderr, exit 1.
//! - `log <file>`: `serve` appends its arguments, tab separated, as a line.
//! - `pid <file>`: `serve` writes its process id to `<file>`.
//! - `tick <file>`: `serve` appends a line to `<file>` every 20 ms while it
//!   runs (shows that the process is gone).
//! - `stderr <text>`: `serve` prints `<text>` to stderr first.
//! - `never-listen`: `serve` waits forever without listening.
//! - `fail <code>`: `serve` ends with `<code>` before listening.
//! - `exit-at <k>`: `serve` ends with exit 1 at `advance <k>`, no answer.
//! - `hang-at <k>`: `serve` stops answering at `advance <k>`.
//! - `linger`: `serve` keeps running after `bye`.

use std::fs;
use std::io::{BufRead, BufReader, Write as _};
use std::net::TcpListener;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

#[path = "../fake_version.rs"]
mod fake_version;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version", "--json"] {
        return fake_version::main(
            r#"{"name":"lohuwika-emu","version":"0.0.0","protocol":{"min":0,"max":0}}"#,
        );
    }
    let script = std::env::current_exe()
        .ok()
        .and_then(|exe| fs::read_to_string(exe.with_file_name("fake-emu.txt")).ok())
        .unwrap_or_default();
    let script = Script(
        script
            .lines()
            .map(|line| {
                let (command, value) = line.split_once(' ').unwrap_or((line, ""));
                (command.to_string(), value.to_string())
            })
            .collect(),
    );
    match args.first().map(String::as_str) {
        Some("list-targets") => list_targets(script.get("targets"), script.get("targets-fail")),
        Some("serve") => serve(&args, &script),
        _ => {
            let _ = writeln!(
                std::io::stderr(),
                "usage: fake-emu --version --json | list-targets | serve ..."
            );
            ExitCode::from(2)
        }
    }
}

/// Commands of `fake-emu.txt`.
struct Script(Vec<(String, String)>);

impl Script {
    fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(command, _)| command == name)
            .map(|(_, value)| value.as_str())
    }
}

fn list_targets(ids: Option<&str>, fail: Option<&str>) -> ExitCode {
    if let Some(text) = fail {
        let _ = writeln!(std::io::stderr(), "{text}");
        let _ = writeln!(std::io::stderr(), "second line");
        return ExitCode::from(1);
    }
    let ids: Vec<&str> = ids
        .map(|ids| ids.split_whitespace().collect())
        .unwrap_or_else(|| vec!["scripted", "esp32s3", "atmega328p"]);
    println!("id          name                      emulator  status");
    for id in ids {
        let (name, emulator, status) = match id {
            "scripted" => ("Scripted microcontroller", "built-in", "available"),
            "esp32s3" => ("ESP32-S3", "QEMU", "not built"),
            _ => ("Fake target", "fake", "available"),
        };
        println!("{id:<12}{name:<26}{emulator:<10}{status}");
    }
    ExitCode::SUCCESS
}

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn serve(args: &[String], script: &Script) -> ExitCode {
    let get = |name: &str| script.get(name);
    if let Some(file) = get("tick").map(str::to_string) {
        std::thread::spawn(move || {
            loop {
                if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&file) {
                    let _ = writeln!(f, "tick");
                }
                sleep(Duration::from_millis(20));
            }
        });
    }
    if let Some(log) = get("log")
        && let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log)
    {
        let _ = writeln!(f, "{}", args.join("\t"));
    }
    if let Some(file) = get("pid") {
        let _ = fs::write(file, std::process::id().to_string());
    }
    if let Some(text) = get("stderr") {
        let _ = writeln!(std::io::stderr(), "{text}");
    }
    if get("never-listen").is_some() {
        loop {
            sleep(Duration::from_millis(100));
        }
    }
    if let Some(code) = get("fail") {
        return ExitCode::from(code.parse::<u8>().unwrap_or(1));
    }
    let number = |name: &str| get(name).and_then(|v| v.parse::<u32>().ok());
    let (exit_at, hang_at) = (number("exit-at"), number("hang-at"));
    let Some(address) = value(args, "--listen").and_then(|a| a.strip_prefix("tcp:")) else {
        let _ = writeln!(std::io::stderr(), "error EMU006: missing option '--listen'");
        return ExitCode::from(2);
    };
    let listener = match TcpListener::bind(address) {
        Ok(listener) => listener,
        Err(error) => {
            let _ = writeln!(
                std::io::stderr(),
                "error EMU006: cannot listen on 'tcp:{address}': {error}"
            );
            return ExitCode::from(1);
        }
    };
    let Ok(bound) = listener.local_addr() else {
        return ExitCode::from(1);
    };
    println!("listening on tcp:{bound}");
    let _ = std::io::stdout().flush();
    let Ok((stream, _)) = listener.accept() else {
        return ExitCode::from(1);
    };
    let Ok(mut writer) = stream.try_clone() else {
        return ExitCode::from(1);
    };
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["advance", k] => {
                let k: u32 = k.parse().unwrap_or(0);
                if exit_at == Some(k) {
                    return ExitCode::from(1);
                }
                if hang_at == Some(k) {
                    loop {
                        sleep(Duration::from_millis(100));
                    }
                }
                let _ = writeln!(writer, "ok {k}");
            }
            ["bye", ..] => break,
            _ => {}
        }
    }
    if get("linger").is_some() {
        loop {
            sleep(Duration::from_millis(100));
        }
    }
    ExitCode::SUCCESS
}
