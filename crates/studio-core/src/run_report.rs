// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

//! Check report of a run (studio#014): the JSON of `lohuwika run --report json`
//! (LoHuWiKa#055, `docs/api/report.md` in LoHuWiKa). Studio only reads it; the
//! values, limits, PASS/FAIL and (report 1.1, LoHuWiKa#142) times come from
//! LoHuWiKa.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::Error;

/// Extension of report files: `<result stem>.json` next to the result CSV.
pub const REPORT_EXTENSION: &str = "json";

/// Report format MAJOR that Studio reads.
pub const REPORT_MAJOR: &str = "1";

/// First report MINOR with a `time` per measurement (LoHuWiKa#142).
pub const REPORT_TIME_MINOR: u32 = 1;

/// Report file of the result `result`: same name, extension `json`.
pub fn report_path(result: &Path) -> PathBuf {
    result.with_extension(REPORT_EXTENSION)
}

/// Column `result` of a measurement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    /// No `.check` (`-`).
    Unchecked,
}

impl Verdict {
    /// `PASS`, `FAIL` or `-`, as LoHuWiKa writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Unchecked => "-",
        }
    }
}

/// One `.meas` of the report.
#[derive(Clone, Debug, PartialEq)]
pub struct Measurement {
    pub name: String,
    /// `None`: undefined (trigger or target not reached).
    pub value: Option<f64>,
    pub unit: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub verdict: Verdict,
    /// Time (s) the value belongs to (report 1.1). `None`: report 1.0, or
    /// LoHuWiKa gives no single time (window function, undefined value).
    pub time: Option<f64>,
}

/// Contents of a report file.
#[derive(Clone, Debug, PartialEq)]
pub struct RunReport {
    pub report_version: String,
    /// Netlist path as LoHuWiKa got it.
    pub netlist: String,
    /// `ok`, `failed` or `error`.
    pub status: String,
    pub measurements: Vec<Measurement>,
    /// `(code, message)`, e.g. `E1001` when checks failed.
    pub errors: Vec<(String, String)>,
}

impl RunReport {
    /// Report 1.1 or later: every measurement carries `time` (studio#031).
    /// Then the netlist is not searched for times.
    pub fn has_times(&self) -> bool {
        has_times(&self.report_version)
    }

    /// Measurements with a `.check`.
    pub fn checked(&self) -> usize {
        self.measurements
            .iter()
            .filter(|m| m.verdict != Verdict::Unchecked)
            .count()
    }

    pub fn passed(&self) -> usize {
        self.measurements
            .iter()
            .filter(|m| m.verdict == Verdict::Pass)
            .count()
    }

    /// Status bar text `<passed>/<total> checks passed` (R2).
    pub fn summary(&self) -> String {
        format!("{}/{} checks passed", self.passed(), self.checked())
    }
}

/// Reads the report `path`. Unreadable: `STU120`; MAJOR not 1: `STU121`.
pub fn read_report(path: &Path) -> Result<RunReport, Error> {
    let text = fs::read_to_string(path).map_err(|error| unreadable(path, error.to_string()))?;
    parse_report(&text, path)
}

/// Reads report text; `path` names the file in errors.
pub fn parse_report(text: &str, path: &Path) -> Result<RunReport, Error> {
    let bad = |reason: String| unreadable(path, reason);
    let root: Value =
        serde_json::from_str(text).map_err(|error| bad(format!("invalid JSON: {error}")))?;
    // Version first: another MAJOR may have other fields.
    let report_version = text_field(&root, "report_version").map_err(&bad)?;
    if report_version.split('.').next() != Some(REPORT_MAJOR) {
        return Err(Error::ReportVersion {
            version: report_version,
        });
    }
    let with_time = has_times(&report_version);
    let measurements = array_field(&root, "measurements")
        .map_err(&bad)?
        .iter()
        .map(|m| measurement(m, with_time))
        .collect::<Result<Vec<_>, _>>()
        .map_err(&bad)?;
    let errors = array_field(&root, "errors")
        .map_err(&bad)?
        .iter()
        .map(|e| Ok((text_field(e, "code")?, text_field(e, "message")?)))
        .collect::<Result<Vec<_>, String>>()
        .map_err(&bad)?;
    Ok(RunReport {
        report_version,
        netlist: text_field(&root, "netlist").map_err(&bad)?,
        status: text_field(&root, "status").map_err(&bad)?,
        measurements,
        errors,
    })
}

/// MINOR of `version` at least [`REPORT_TIME_MINOR`]. No or unreadable MINOR:
/// 1.0 rules.
fn has_times(version: &str) -> bool {
    version
        .split('.')
        .nth(1)
        .and_then(|minor| minor.parse::<u32>().ok())
        .is_some_and(|minor| minor >= REPORT_TIME_MINOR)
}

fn unreadable(path: &Path, reason: String) -> Error {
    Error::ReportUnreadable {
        path: path.to_path_buf(),
        reason,
    }
}

pub(crate) fn missing(name: &str) -> String {
    format!("field '{name}' missing or wrong type")
}

pub(crate) fn text_field(value: &Value, name: &str) -> Result<String, String> {
    value
        .get(name)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| missing(name))
}

pub(crate) fn array_field<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    value
        .get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| missing(name))
}

/// Number or `null`.
pub(crate) fn number_field(value: &Value, name: &str) -> Result<Option<f64>, String> {
    match value.get(name) {
        Some(Value::Null) => Ok(None),
        Some(number) => number.as_f64().map(Some).ok_or_else(|| missing(name)),
        None => Err(missing(name)),
    }
}

/// `with_time`: report 1.1 or later, `time` read (number or `null`).
fn measurement(value: &Value, with_time: bool) -> Result<Measurement, String> {
    let verdict = match text_field(value, "result")?.as_str() {
        "PASS" => Verdict::Pass,
        "FAIL" => Verdict::Fail,
        "-" => Verdict::Unchecked,
        other => return Err(format!("unknown result '{other}'")),
    };
    Ok(Measurement {
        name: text_field(value, "name")?,
        value: number_field(value, "value")?,
        unit: text_field(value, "unit")?,
        min: number_field(value, "min")?,
        max: number_field(value, "max")?,
        verdict,
        // Missing `time` in 1.1+: no time (014 reads any 1.x without it).
        // Wrong type: STU120.
        time: if with_time && value.get("time").is_some() {
            number_field(value, "time")?
        } else {
            None
        },
    })
}

/// Times of measurements, for R3: `(name, time)` of every
/// `.meas tran <name> find <signal> at=<t>` line of `netlist`, name in lower
/// case. Only for report 1.0 (no times); 1.1 gives them in `time`. `at=` is
/// the only time written in the netlist itself. Other functions (`trig`/`targ`, `max`, ...) give none:
/// their times would need the measurement logic of LoHuWiKa.
pub fn measure_times(netlist: &str) -> Vec<(String, f64)> {
    let mut times = Vec::new();
    for line in logical_lines(netlist) {
        // `at = 3m` and `at \t=  3m` are the same as `at=3m`. After the join
        // only single spaces are left, so one replace per side is enough.
        let line = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace(" =", "=")
            .replace("= ", "=");
        let words: Vec<String> = line
            .split_whitespace()
            .map(str::to_ascii_lowercase)
            .collect();
        let [directive, analysis, name, function, rest @ ..] = words.as_slice() else {
            continue;
        };
        if !matches!(directive.as_str(), ".meas" | ".measure")
            || analysis != "tran"
            || function != "find"
        {
            continue;
        }
        if let Some(t) = rest
            .iter()
            .find_map(|w| w.strip_prefix("at="))
            .and_then(spice_number)
        {
            times.push((name.clone(), t));
        }
    }
    times
}

/// Lines with `+` continuation lines joined; comments (`*`) and text after
/// `;` dropped. The first line is the title.
fn logical_lines(netlist: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in netlist.lines().skip(1) {
        let text = raw.split(';').next().unwrap_or("").trim();
        if text.starts_with('*') || text.is_empty() {
            continue;
        }
        if let Some(more) = text.strip_prefix('+')
            && let Some(last) = lines.last_mut()
        {
            last.push(' ');
            last.push_str(more);
        } else {
            lines.push(text.to_string());
        }
    }
    lines
}

/// SPICE number with scale suffix (`3m`, `2.5u`, `1e-3`, `10ms`). `None` for
/// anything else, e.g. a parameter `{t1}`. The suffix is applied as decimal
/// exponent (`3m` is exactly `3e-3`), as LoHuWiKa reads it.
pub fn spice_number(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    let sign = if text.starts_with('-') { "-" } else { "" };
    let bytes = digits.as_bytes();
    let mut end = bytes
        .iter()
        .position(|b| !(b.is_ascii_digit() || *b == b'.'))
        .unwrap_or(bytes.len());
    if !bytes[..end].iter().any(u8::is_ascii_digit) {
        return None;
    }
    let mut exponent = 0_i32;
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let start = end + 1 + usize::from(matches!(bytes.get(end + 1), Some(b'-' | b'+')));
        let stop = bytes[start.min(bytes.len())..]
            .iter()
            .position(|b| !b.is_ascii_digit())
            .map_or(bytes.len(), |n| start + n);
        if stop > start {
            exponent = digits[end + 1..stop].parse().ok()?;
            end = stop;
        }
    }
    let mantissa = &digits[..digits[..end].find(['e', 'E']).unwrap_or(end)];
    let suffix = digits[end..].to_ascii_lowercase();
    if !suffix.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let scale = if suffix.starts_with("meg") {
        6
    } else if suffix.starts_with("mil") {
        // Length unit (25.4 um), not a time.
        return None;
    } else {
        match suffix.chars().next() {
            Some('t') => 12,
            Some('g') => 9,
            Some('k') => 3,
            Some('m') => -3,
            Some('u') => -6,
            Some('n') => -9,
            Some('p') => -12,
            Some('f') => -15,
            // No suffix, or a unit (`s`).
            _ => 0,
        }
    };
    let value: f64 = format!("{sign}{mantissa}e{}", exponent.checked_add(scale)?)
        .parse()
        .ok()?;
    value.is_finite().then_some(value)
}
