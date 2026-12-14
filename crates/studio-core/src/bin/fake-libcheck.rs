// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Test helper only (studio#018): stands in for
//! `lohuwika-libcheck check --format=json <file>` to test process handling and
//! the report. Lines of the checked file say what to do:
//!
//! - `default = -<number>`: error `E0033` at that line.
//! - `# fake: other`: warning `W0110` without line.
//! - `# fake: garbage`: print text that is no JSON, exit 0.
//! - `# fake: exit <code> <text>`: write `<text>` to stderr, exit `<code>`.
//!
//! The real rules are checked by the real `lohuwika-libcheck`.

use std::fs;
use std::io::Write as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [command, format, file] = args.as_slice() else {
        return usage();
    };
    if command != "check" || format != "--format=json" {
        return usage();
    }
    let text = fs::read_to_string(file).unwrap_or_default();
    let mut items = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("# fake: exit ") {
            let (code, message) = rest.split_once(' ').unwrap_or((rest, ""));
            let _ = writeln!(std::io::stderr(), "{message}");
            return ExitCode::from(code.parse::<u8>().unwrap_or(9));
        }
        if line == "# fake: garbage" {
            println!("this is not json");
            return ExitCode::SUCCESS;
        }
        if line == "# fake: other" {
            items.push(item("W0110", "warning", "part has no tests", 0));
        }
        if let Some(value) = line.strip_prefix("default = -") {
            items.push(item(
                "E0033",
                "error",
                &format!("`default` (-{value}) is outside the limits"),
                index + 1,
            ));
        }
    }
    let errors = items.iter().filter(|i| i.contains("\"error\"")).count();
    println!(
        "{{\n  \"schema\": \"lohuwika-libcheck-diagnostics/1\",\n  \"diagnostics\": [{}],\n  \"summary\": {{\"files\": 1, \"errors\": {errors}, \"warnings\": {}}}\n}}",
        items.join(",\n"),
        items.len() - errors
    );
    if errors > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn item(code: &str, severity: &str, message: &str, line: usize) -> String {
    format!(
        "{{\"code\": \"{code}\", \"severity\": \"{severity}\", \"message\": \"{message}\", \"file\": \"x\", \"line\": {line}, \"column\": 1, \"length\": 1, \"hint\": \"\", \"explain\": \"lohuwika-libcheck explain {code}\"}}"
    )
}

fn usage() -> ExitCode {
    let _ = writeln!(
        std::io::stderr(),
        "usage: fake-libcheck check --format=json <file>"
    );
    ExitCode::from(2)
}
